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

KEY1 = '8h4k2m9xv6c1r5n3j7y0p2b8d4f6g9s1a3l5e7u0i2o4t3w7q5zd'
KEY2 = 'q2w4e6r8t1y3u5i7o9p2a4s6d8f0g1h3j5k7l9z2x4c6v8b0n1m3b5v7'
LONG_STUB = 'const k1=' + json.dumps(KEY1) + ', k2=' + json.dumps(KEY2) + ''';
const a=k1+'/rating', b=k2+'/rating', probe=k1+'/probe';
const kindA=a+'#rating.score', kindB=b+'#rating.score';
const subject='item:'+k1+'/bridge';
const makeAccess=(identity, reads, writes, approvedWrites=[])=>({identity,'declared-reads':reads,'declared-writes':writes,'approved-reads':[], 'approved-writes':approvedWrites});
let access=[makeAccess(a,[kindA],[]), makeAccess(b,[kindB],[]), makeAccess(probe,[probe+'#probe.one'],[probe+'#probe.one'],[probe+'#probe.one'])];
let changed=()=>{}, n=0;
window.approvals=[];
window.changeRequest=()=>{ n++; access[2]=makeAccess(probe,[probe+'#probe.one',probe+'#probe.new'+n],[probe+'#probe.one'],[probe+'#probe.one']); changed({type:'changed'}); };
const makeDraft=(id,kind,owner)=>({id,space:'default',subject,kind,value:[1],basis:'opinion',author:'self',voice:'agent:'+owner,prov:{capability:owner,source:'test'}});
const drafts=[makeDraft('d:1',kindA,a),makeDraft('d:2',kindB,b)];
const makeRow=(id,kind,owner)=>({id,space:'default',subject,kind,author:'self',voice:'self',basis:'opinion',value:[1],seq:1,state:'stated',prov:{capability:owner,source:'test'}});
window.watane={call:async(name,args)=>{
 if(name==='api.drafts')return{ok:drafts};
 if(name==='owner.access')return{ok:access};
 if(name==='owner.self-identity')return{ok:k1+'/attitudes'};
 if(name==='owner.self-state-access')return{ok:[]};
 if(name==='owner.draft-dates')return{ok:[{id:'d:1','drafted-at':null,'replaces-self':false},{id:'d:2','drafted-at':null,'replaces-self':false}]};
 if(name==='api.roles'||name==='api.claims')return{ok:[]};
 if(name==='api.current')return{ok:[makeRow('a:1',kindA,a),makeRow('a:2',kindB,b)]};
 if(name==='api.get')return{ok:{title:'Bridge'}};
 if(name==='api.attributions')return{ok:[]};
 if(name==='owner.approve'||name==='owner.allow-self-state'){window.approvals.push({name,args});return{ok:null};}
 return{ok:[]};
},on:handler=>{changed=handler}};
'''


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

    # S661 F2.1/P2.5: real keys fit at phone width, and repeated activation
    # of a changed card does not approve any newly declared kind.
    for width in (375, 1280):
        page = browser.new_page(viewport={'width': width, 'height': 900})
        page.route('**/watane.js', lambda route: route.fulfill(status=200, content_type='application/javascript', body=LONG_STUB))
        page.goto(origin + '?space=default')
        page.locator('#draft-list article').first.wait_for()
        page.locator('.attitude-list article').first.wait_for()
        page.locator('details').evaluate_all('(rows) => rows.forEach(row => row.open = true)')
        assert page.evaluate('document.documentElement.scrollWidth <= innerWidth'), f'S661 overflow at {width}px'
        for line in page.locator('.author-line, #draft-list .eyebrow').all_text_contents():
            assert KEY1 not in line and KEY2 not in line, f'full publisher key in running text at {width}px: {line}'
        page.evaluate('window.changeRequest()')
        card = page.locator(f'article[data-identity="{KEY1}/probe"]')
        card.get_by_text('This request changed', exact=False).wait_for()
        for action in ('approve-all', 'approve', 'allow-self'):
            assert card.locator(f'[data-focus$=":{action}"]').is_disabled(), (width, action)
        button = card.locator('[data-focus$=":approve-all"]')
        button.scroll_into_view_if_needed()
        box = button.bounding_box()
        assert box
        page.mouse.dblclick(box['x'] + box['width'] / 2, box['y'] + box['height'] / 2)
        assert page.evaluate('window.approvals.length') == 0, f'double-click approved at {width}px'
        card.get_by_role('button', name='I have read the new request').click()
        assert page.evaluate('document.activeElement?.dataset.identity') == f'{KEY1}/probe'
        page.get_by_role('status').filter(has_text='Nothing was approved yet').wait_for()
        page.evaluate('window.changeRequest()')
        acknowledgement = card.get_by_role('button', name='I have read the new request')
        acknowledgement.focus()
        page.keyboard.down('Enter')
        page.keyboard.press('Enter')
        page.keyboard.press('Enter')
        page.keyboard.up('Enter')
        assert page.evaluate('window.approvals.length') == 0, f'held Enter approved at {width}px'
        page.close()

    # S665 F1.1: automatic focus must not turn a held approval key into an acknowledgement.
    for width in (375, 1280):
        page = browser.new_page(viewport={'width': width, 'height': 900})
        page.route('**/watane.js', lambda route: route.fulfill(status=200, content_type='application/javascript', body=LONG_STUB))
        page.goto(origin + '?space=default')
        card = page.locator(f'article[data-identity="{KEY1}/probe"]')
        approve = card.locator('[data-focus$=":approve-all"]')
        approve.wait_for()
        approve.focus()
        page.evaluate('window.changeRequest()')
        page.wait_for_function('() => document.activeElement?.dataset.focus?.endsWith(":acknowledge")')
        page.keyboard.down('Enter')
        page.keyboard.press('Enter')
        page.keyboard.up('Enter')
        assert card.get_by_text('This request changed', exact=False).count() == 1, f'held Enter acknowledged unread at {width}px'
        page.wait_for_timeout(350)
        page.keyboard.press('Enter')
        page.get_by_role('status').filter(has_text='Nothing was approved yet').wait_for()
        assert page.evaluate('window.approvals.length') == 0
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
