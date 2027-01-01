"""Capture S626's access card and statement list at the requested widths."""
import subprocess
import shutil
import sys
import time
import urllib.request
from pathlib import Path

from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "factory/evidence/S626"
PORT = 4173
MOCK = r'''
window.watane = {
  on() {},
  async call(name, args) {
    if (name === 'api.drafts' || name === 'api.roles' || name === 'api.claims' || name === 'sharing.spaces' || name === 'owner.followed') return {ok: []};
    if (name === 'owner.access') return {ok: [{identity: 'local/rating',
      'declared-reads': ['local/rating#subject.item'], 'declared-writes': ['local/rating#rating.score'],
      'approved-reads': ['local/rating#subject.item'], 'approved-writes': ['local/rating#rating.score']}]};
    if (name === 'owner.self-state-access') return {ok: []};
    if (name === 'api.current') return {ok: [
      {id:'a:1',space:'default',subject:'item:1',kind:'local/rating#rating.score',author:'self',voice:'self',value:[8],basis:'opinion',prov:{capability:'local/rating',space:'default',source:'agent-assisted:a:7'},seq:1,state:'stated'},
      {id:'a:2',space:'default',subject:'item:2',kind:'local/rating#rating.score',author:'self',voice:'self',value:[7],basis:'assessment',prov:{capability:'local/rating',space:'default',source:'direct'},seq:2,state:'stated'},
      {id:'a:3',space:'default',subject:'item:1',kind:'local/rating#rating.score',author:'self',voice:'agent:local/rating/rater/careful',value:[6],basis:'assessment',prov:{capability:'local/rating',space:'default',source:'role'},seq:3,state:'stated'},
      {id:'a:4',space:'default',subject:'item:1',kind:'local/rating#rating.score',author:'self',voice:'agent:local/rating/rater/careful/judge/jev',value:[9],basis:'assessment',prov:{capability:'local/rating',space:'default',source:'role'},seq:4,state:'stated'}]};
    if (name === 'api.attributions') return {ok: [
      {id:'a:1','stated-by':'page','named-mod':null},
      {id:'a:2','stated-by':'local/rating','named-mod':'local/triage'},
      {id:'a:3','stated-by':'local/rating','named-mod':null},
      {id:'a:4','stated-by':'local/rating','named-mod':null}]};
    if (name === 'api.get') return {ok:{title:'Release readiness'}};
    return {ok: []};
  }
};
'''


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    server = subprocess.Popen([sys.executable, "-m", "http.server", str(PORT), "--bind", "127.0.0.1", "--directory", str(ROOT / "ui")],
                              cwd=ROOT, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
    try:
        for _ in range(100):
            try:
                urllib.request.urlopen(f"http://127.0.0.1:{PORT}/", timeout=1).close()
                break
            except OSError:
                if server.poll() is not None:
                    raise RuntimeError(server.stderr.read().decode())
                time.sleep(0.1)
        else:
            raise RuntimeError("Screenshot server did not start")
        with sync_playwright() as playwright:
            browser = playwright.chromium.launch(headless=True, executable_path=shutil.which("chromium"))
            for width in (375, 1280):
                page = browser.new_page(viewport={"width": width, "height": 900}, device_scale_factor=1)
                page.route("**/watane.js", lambda route: route.fulfill(status=200, content_type="application/javascript", body=MOCK))
                page.goto(f"http://127.0.0.1:{PORT}/", wait_until="networkidle")
                access = page.locator('section[aria-labelledby="access-title"] article').first
                access.get_by_text("This mod may draft for you, but not state as you.", exact=False).wait_for()
                statements = page.locator(".attitude-list")
                statements.get_by_text("You, confirmed from a draft by “Rating”", exact=False).wait_for()
                statements.get_by_text("You, stated by “Rating”", exact=False).wait_for()
                statements.get_by_text("for “Triage”", exact=False).wait_for()
                assert statements.locator('details.full-names').filter(has_text="agent:local/rating/rater/careful/judge/jev").count() == 1
                assert page.evaluate("document.documentElement.scrollWidth <= window.innerWidth"), f"horizontal overflow at {width}px"
                access.screenshot(path=str(OUT / f"access-{width}.png"))
                statements.screenshot(path=str(OUT / f"statements-{width}.png"))
                page.close()
            browser.close()
    finally:
        server.terminate()
        server.wait(timeout=10)


if __name__ == "__main__":
    main()
