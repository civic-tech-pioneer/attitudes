"""Capture S665's changed owner-page sections (store TECHNICAL 6)."""
import shutil
import subprocess
import sys
import time
import urllib.request
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / 'factory/evidence/S665'
PORT = 4174
MOCK = r'''
window.__access = [{identity:'local/ranking',
 'declared-reads':['local/ranking#subject.item','local/ranking#triage.item'],
 'declared-writes':['local/ranking#subject.item','local/ranking#triage.item'],
 'approved-reads':['local/ranking#subject.item'], 'approved-writes':['local/ranking#triage.item']},
 {identity:'local/probe', 'declared-reads':['local/probe#rating.score'], 'declared-writes':[],
 'approved-reads':['local/probe#rating.score'], 'approved-writes':[]}];
window.watane = {
 on(handler) { window.__changed = () => handler({type:'changed'}); },
 async call(name) {
  if (name === 'api.drafts') return {ok:[{id:'d:1',space:'default',subject:'s:1',kind:'rating.score',value:[1],basis:'opinion',author:'self',voice:'agent:local/ranking',prov:{capability:'local/ranking',source:'test'},seq:1,state:'draft'}]};
  if (name === 'owner.access') return {ok:window.__access};
  if (name === 'owner.self-state-access') return {ok:[]};
  if (name === 'owner.draft-dates') return {ok:[{id:'d:1','drafted-at':null,'replaces-self':true}]};
  if (name === 'api.get') return {ok:{title:'Neighborhood budget'}};
  if (name === 'api.current') return {ok:[{id:'a:1',space:'default',subject:'s:1',kind:'rating.score',author:'self',voice:'self',basis:'opinion',value:[1],seq:1,state:'stated',prov:{capability:'local/ranking',source:'direct'}}]};
  if (name === 'api.attributions') return {ok:[{id:'a:1','stated-by':'local/ranking','named-mod':null}]};
  return {ok:[]};
 }
};
'''


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    server = subprocess.Popen([sys.executable, '-m', 'http.server', str(PORT), '--bind', '127.0.0.1', '--directory', str(ROOT / 'ui')], cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    try:
        for _ in range(100):
            try:
                urllib.request.urlopen(f'http://127.0.0.1:{PORT}/', timeout=1).close()
                break
            except OSError:
                if server.poll() is not None:
                    raise RuntimeError(server.stderr.read().decode())
                time.sleep(0.1)
        with sync_playwright() as playwright:
            browser = playwright.chromium.launch(headless=True, executable_path=shutil.which('chromium'))
            for width in (375, 1280):
                page = browser.new_page(viewport={'width': width, 'height': 900}, device_scale_factor=1)
                page.route('**/watane.js', lambda route: route.fulfill(status=200, content_type='application/javascript', body=MOCK))
                page.goto(f'http://127.0.0.1:{PORT}/', wait_until='networkidle')
                access = page.locator('section[aria-labelledby="access-title"] article').first
                access.get_by_role('button', name='Let this mod state as you').wait_for()
                page.locator('#draft-list').get_by_text('Neighborhood budget').wait_for()
                page.locator('.attitude-list .author-line').wait_for()
                assert page.evaluate('document.documentElement.scrollWidth <= window.innerWidth')
                access.screenshot(path=str(OUT / f'access-{width}.png'))
                approved_only = page.locator('article[data-identity="local/probe"]')
                assert approved_only.locator('.asks, [data-focus$=":approve-all"]').count() == 0
                approved_only.screenshot(path=str(OUT / f'approved-only-{width}.png'))
                page.locator('#draft-list article').first.screenshot(path=str(OUT / f'draft-{width}.png'))
                page.locator('.attitude-list article').first.screenshot(path=str(OUT / f'statement-{width}.png'))
                page.get_by_role('button', name='Replace mine with this').click()
                status = page.get_by_role('status').filter(has_text='Draft confirmed. If your statement was still current, this draft replaced it.')
                status.wait_for()
                status.screenshot(path=str(OUT / f'replacement-status-{width}.png'))
                page.evaluate("window.__access = [{...window.__access[0], 'declared-reads':[...window.__access[0]['declared-reads'], 'local/ranking#new.kind']}, window.__access[1]]; window.__changed()")
                access.get_by_text('This request changed').wait_for()
                access.screenshot(path=str(OUT / f'changed-request-{width}.png'))
                page.close()
            browser.close()
    finally:
        server.terminate()
        server.wait(timeout=10)


if __name__ == '__main__':
    main()
