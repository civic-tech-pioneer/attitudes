#!/usr/bin/env python3
"""Light and dark screenshots of every view of the attitudes page and kit (design/TECHNICAL.md section 6).

Usage: python3 scripts/screens.py OUT_DIR. Needs `npm ci` in ui-src and Python Playwright with Chromium.
Runs the vite dev server and answers /watane.js with fixture data, so nothing is added to ui/.
"""
import json
import pathlib
import subprocess
import sys
import time
import urllib.request

from playwright.sync_api import sync_playwright

ROOT = pathlib.Path(__file__).resolve().parents[1]
PORT = 5199
BASE = f'http://localhost:{PORT}'
AGENT = 'agent:local/rating/rater/careful'
FIXTURES = {
    'api.drafts': [
        {'id': 'd1', 'space': 'default', 'subject': 'item:release-4.2', 'kind': 'local/rating/score', 'value': [4, 1],
         'basis': 'assessment', 'author': 'local/rating', 'voice': AGENT,
         'prov': {'capability': 'rating', 'source': 'session:mock-1'}},
        {'id': 'd2', 'space': 'default', 'subject': 'item:bridge-plan', 'kind': 'local/ranking/order', 'value': [2],
         'basis': 'opinion', 'author': 'Ada Ito', 'voice': 'self',
         'prov': {'capability': 'ranking', 'source': 'page'}},
    ],
    'owner.access': [
        {'identity': 'local/rating', 'declared-reads': ['local/rating/score', 'local/rating/work'],
         'declared-writes': ['local/rating/score'], 'approved-reads': ['local/rating/score'], 'approved-writes': []},
    ],
    'api.roles': [
        {'identity': 'local/rating', 'name': 'rater', 'profile': 'careful', 'worklist': 'local/rating/work',
         'item-kind': 'local/rating/item', 'output-kind': 'local/rating/score', 'basis': 'assessment',
         'mode': 'draft', 'enabled': True},
    ],
}
MOCK = ('window.watane = { call: async (name) => ({ ok: (%s)[name] ?? null }), on: () => {} };'
        % json.dumps(FIXTURES))
# (view, page, locator or None for the whole page, prepare)
VIEWS = [
    ('owner', '/', None, None),
    ('access', '/', 'section[aria-labelledby="access-title"]', None),
    ('demo-replay', '/', '.demo-card', None),
    ('attitude-table', '/gallery.html', '#table', None),
    ('lens', '/gallery.html', '#lens', None),
    ('worklist', '/gallery.html', '#worklist', None),
    ('inside-view', '/gallery.html', '#inside', None),
    ('provenance-open', '/', 'ul > li:first-child article', 'details.kit-provenance'),
]
SIZES = {'desktop': {'width': 1280, 'height': 900}, '375': {'width': 375, 'height': 812}}


def wait_for_server():
    for _ in range(100):
        try:
            urllib.request.urlopen(BASE + '/', timeout=1)
            return
        except OSError:
            time.sleep(0.2)
    raise SystemExit('vite dev server did not start')


def main():
    out = pathlib.Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    server = subprocess.Popen(['npx', 'vite', '--port', str(PORT), '--strictPort'], cwd=ROOT / 'ui-src',
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        wait_for_server()
        with sync_playwright() as playwright:
            chromium = pathlib.Path('/opt/pw-browsers/chromium')
            browser = playwright.chromium.launch(executable_path=str(chromium) if chromium.exists() else None)
            for scheme in ('light', 'dark'):
                for size, viewport in SIZES.items():
                    context = browser.new_context(viewport=viewport, color_scheme=scheme,
                                                  reduced_motion='reduce', device_scale_factor=2)
                    context.route('**/watane.js', lambda route: route.fulfill(
                        content_type='text/javascript', body=MOCK))
                    page = context.new_page()
                    for view, path, selector, opener in VIEWS:
                        page.goto(BASE + path)
                        page.wait_for_load_state('networkidle')
                        page.evaluate('document.fonts.ready')
                        if path == '/':
                            page.get_by_role('heading', name='Pending drafts').wait_for()
                            page.locator('.kit-table-scroll').wait_for()
                        if opener:
                            page.locator(opener).first.evaluate('element => element.open = true')
                        target = out / f'{view}-{size}-{scheme}.png'
                        if selector:
                            page.locator(selector).first.screenshot(path=str(target))
                        else:
                            page.screenshot(path=str(target), full_page=True)
                        width = page.evaluate('document.documentElement.scrollWidth')
                        if width > viewport['width']:
                            raise SystemExit(f'{view} {size} {scheme}: page scrolls sideways ({width}px)')
                        print(target)
                    context.close()
            browser.close()
    finally:
        server.terminate()
        server.wait()


if __name__ == '__main__':
    main()
