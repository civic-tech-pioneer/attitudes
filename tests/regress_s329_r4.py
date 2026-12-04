"""S329 round 4: Retract stays visible in the list and linked view at common widths (TECHNICAL 6)."""
import json
import threading
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlparse

from playwright.sync_api import sync_playwright


UI = Path(__file__).resolve().parents[1] / 'ui'
ROWS = [
    dict(id=f'a:{i}', space='default', subject=f's:{i}', kind='rating#score', author='self',
         voice='self' if i == 1 else 'agent:local/attitudes-consumer', basis='opinion',
         value=[i], seq=i, state='stated',
         prov=dict(capability='rating', source='agent-assisted:a:14' if i == 3 else 'leak check'))
    for i in range(1, 4)
]
STUB = 'window.watane = { call: async (name, args) => {\n' + '\n'.join([
    "if (name === 'api.drafts' || name === 'api.roles') return {ok: []};",
    "if (name === 'owner.access') return {ok: [{identity:'rating', 'declared-reads':['rating#score'], 'declared-writes':[], 'approved-reads':['rating#score'], 'approved-writes':[]}]};",
    f"if (name === 'api.current') return {{ok: {json.dumps(ROWS)}}};",
    "if (name === 'api.get') return {ok: {title: 'A subject'}};",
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
                for width in (375, 1280, 1440):
                    page = browser.new_page(viewport={'width': width, 'height': 800})
                    for linked in (False, True):
                        query = '?space=default&subject=s%3A1&kind=rating%23score' if linked else '?space=default'
                        page.goto(origin + query)
                        page.locator('.attitude-list button[data-focus]').first.wait_for()
                        if linked:
                            page.locator('.linked-attitude').first.wait_for()
                        clipped = page.evaluate('''() => {
                          const box = document.querySelector('.attitude-list').getBoundingClientRect();
                          return [...document.querySelectorAll('.attitude-list button[data-focus]')]
                            .map(b => b.getBoundingClientRect())
                            .filter(r => r.left < box.left || r.right > box.right || r.left < 0 || r.right > innerWidth).length;
                        }''')
                        assert clipped == 0, f'{clipped} Retract buttons are cut off at {width} px (linked={linked})'
                    page.close()
            finally:
                browser.close()
    finally:
        server.shutdown()
        server.server_close()
        thread.join()
    print('S329: Retract visible at 375, 1280 and 1440 in list and linked view')


if __name__ == '__main__':
    main()
