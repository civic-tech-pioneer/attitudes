"""S340 (#88, #81): the owner list on a real browser: the linked ring in view, no gap after the author, one retract per fast double Enter, ids that wrap between their parts (TECHNICAL 6)."""
import json
import threading
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlparse

from playwright.sync_api import sync_playwright


UI = Path(__file__).resolve().parents[1] / 'ui'
LONG = 'local/attitudes-consumer#rating.item:12'
ROWS = [
    dict(id=f'a:{i}', space='default', subject=LONG if i == 6 else f's:{i}', kind='rating#score', author='self',
         voice='self' if i % 2 else 'agent:local/attitudes-consumer', basis='opinion',
         value=[i], seq=i, state='stated', prov=dict(capability='rating', source='leak check'))
    for i in range(1, 7)
]
STUB = 'window.retracts = []; let rows = ' + json.dumps(ROWS) + ';\nwindow.watane = { call: async (name, args) => {\n' + '\n'.join([
    "if (name === 'api.drafts' || name === 'api.roles') return {ok: []};",
    "if (name === 'owner.access') return {ok: [{identity:'rating', 'declared-reads':['rating#score'], 'declared-writes':[], 'approved-reads':['rating#score'], 'approved-writes':[]}]};",
    "if (name === 'api.current') return {ok: rows};",
    "if (name === 'api.get') return {ok: {title: 'A subject'}};",
    "if (name === 'owner.retract') { window.retracts.push(args.id); rows = rows.filter(row => row.id !== args.id); return {ok: null}; }",
    'return {ok: []};',
]) + '\n}, on: () => {} };'


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(UI), **kwargs)

    def do_GET(self):
        if urlparse(self.path).path == '/watane.js':
            data = STUB.encode()
            self.send_response(200)
            self.send_header('Content-Type', 'text/javascript')
            self.send_header('Content-Length', str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return
        super().do_GET()

    def log_message(self, *_):
        pass


def check(browser, origin):
    for width in (375, 1280, 1440):
        for scheme in ('light', 'dark'):
            page = browser.new_page(viewport={'width': width, 'height': 800}, color_scheme=scheme)
            # #88 P5.1: the linked card's ring (outline + offset) lies inside the viewport.
            page.goto(origin + '?space=default&subject=s%3A2&kind=rating%23score')
            page.locator('.linked-attitude').first.wait_for()
            page.wait_for_timeout(300)
            top, bottom, height = page.evaluate('''() => {
              const card = document.querySelector('.linked-attitude article');
              const r = card.getBoundingClientRect(); const cs = getComputedStyle(card);
              const out = parseFloat(cs.outlineWidth) + parseFloat(cs.outlineOffset);
              return [r.top - out, r.bottom + out, innerHeight]; }''')
            assert top >= 0 and bottom <= height, f'linked highlight ring cut off at {width} px ({scheme}): ring spans {top}..{bottom} in a {height} px view'
            # #88 author line: the voice text follows the author's name, no column gap after "self".
            gap = page.evaluate('''() => {
              const voice = document.querySelector('.attitude-list .author-line .kit-voice');
              const strong = voice.querySelector('strong').getBoundingClientRect();
              const small = voice.querySelector('small').getBoundingClientRect();
              return Math.abs(small.top - strong.top) < strong.height ? small.left - strong.right : 0; }''')
            assert gap < 16, f'gap of {gap} px after the author at {width} px'
            # P1.2: nor between the voice and the " · " that follows it.
            after = page.evaluate('''() => {
              const voice = document.querySelector('.attitude-list .author-line .kit-voice');
              let text = voice.nextSibling; while (!text.data?.includes('\\u00b7')) text = text.nextSibling; const dot = text.data.indexOf('\u00b7');
              const range = document.createRange(); range.setStart(text, dot); range.setEnd(text, dot + 1);
              const r = range.getBoundingClientRect(); const v = voice.getBoundingClientRect();
              return Math.abs(r.bottom - v.bottom) < r.height ? r.left - v.right : 0; }''')
            assert after < 16, f'gap of {after} px between the voice and its separator at {width} px'
            page.close()
    # #81, F1.1: at a narrow width a long subject id wraps, and only between its parts, never inside one.
    for width in (280, 320):
        page = browser.new_page(viewport={'width': width, 'height': 800})
        page.goto(origin + '?space=default')
        page.locator('.attitude-list article > p code').first.wait_for()
        parts, lines = page.evaluate('''() => {
          const code = [...document.querySelectorAll('.attitude-list article > p code')].find(c => c.textContent.includes('attitudes-consumer'));
          const range = document.createRange(); const tops = new Map();
          const walk = document.createTreeWalker(code, NodeFilter.SHOW_TEXT);
          for (let node = walk.nextNode(); node; node = walk.nextNode())
            for (let i = 0; i < node.length; i++) { range.setStart(node, i); range.setEnd(node, i + 1);
              const y = Math.round(range.getBoundingClientRect().top);
              tops.set(node, [...(tops.get(node) ?? []), y]); }
          const split = [...tops.entries()].filter(([, ys]) => new Set(ys).size > 1).map(([node]) => node.data);
          return [split, new Set([...tops.values()].flat()).size]; }''')
        assert lines > 1, f'the id did not wrap at {width} px; the check needs a wrap'
        assert not parts, f'an id broke inside a part at {width} px: {parts}'
        page.close()
    # #88 P3.3: a fast double Enter on Retract retracts one attitude.
    page = browser.new_page(viewport={'width': 1280, 'height': 800})
    page.goto(origin + '?space=default')
    page.locator('.attitude-list button[data-focus]').first.wait_for()
    page.locator('.attitude-list button[data-focus]').first.focus()
    page.keyboard.press('Enter')
    page.wait_for_function('() => document.activeElement?.dataset.focus === "retract:a:2"')
    page.keyboard.press('Enter')
    page.wait_for_timeout(400)
    retracts = page.evaluate('() => window.retracts')
    assert retracts == ['a:1'], f'a fast double Enter retracted {retracts}'
    page.close()


def main():
    server = ThreadingHTTPServer(('127.0.0.1', 0), Handler)
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    origin = f'http://127.0.0.1:{server.server_port}/'
    try:
        with sync_playwright() as playwright:
            local = Path('/usr/bin/chromium')
            browser = playwright.chromium.launch(
                executable_path=str(local) if local.is_file() else None,
                args=['--no-sandbox'] if local.is_file() else [],
            )
            try:
                check(browser, origin)
            finally:
                browser.close()
    finally:
        server.shutdown()
        server.server_close()
        thread.join()
    print('S340: ring in view, no author gap, ids wrap between parts, one retract per double Enter')


if __name__ == '__main__':
    main()
