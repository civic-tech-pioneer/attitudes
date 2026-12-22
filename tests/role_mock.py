"""Exercise the fixture role with a scripted sessions provider (TECHNICAL 5, 6)."""
import json
import sys
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
import urllib.request
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[1]
ROLE = ROOT / 'tests/fixtures/aggregate'
CASSETTE = json.loads((ROLE / 'cassette.json').read_text())
SPACE = CASSETTE['space']
IDENTITY = 'local/aggregate-probe'
ITEM = IDENTITY + '#subject.item'
WORK = IDENTITY + '#rating.todo'
SCORE = IDENTITY + '#rating.score'
MOCK_REPO = 'https://github.com/civic-tech-pioneer/agentic-harness.git'
MOCK_COMMIT = '0caea4fdb97d2c7f414d19f9e1d2f25f2f8bb0df'  # agentic-harness main


def command(*args, cwd=None):
    p = subprocess.run(args, cwd=cwd, text=True, capture_output=True)
    if p.returncode:
        raise RuntimeError(f'{args}:\n{p.stdout}\n{p.stderr}')
    return p.stdout


def mock_source(dest):
    source = os.environ.get('AGENT_MOCK_DIR')
    if source:
        return Path(source).resolve()
    checkout = dest / 'agentic-harness'
    command('git', 'clone', '--quiet', '--filter=blob:none', MOCK_REPO, str(checkout))
    command('git', 'fetch', '--quiet', 'origin', MOCK_COMMIT, cwd=checkout)
    command('git', 'checkout', '--quiet', MOCK_COMMIT, cwd=checkout)
    return checkout / 'mock'


def copy_mod(source, dest):
    shutil.copytree(source, dest, ignore=shutil.ignore_patterns('.git', 'target', 'node_modules', '.watane-dev.json', 'logic.wasm'))


def setup_preview(tmp):
    mock = mock_source(tmp)
    copy_mod(ROOT, tmp / 'attitudes')
    copy_mod(ROLE, tmp / 'aggregate')
    # Local provider paths are regenerated inside the disposable checkout.
    (tmp / 'attitudes/.watane-dev.json').write_text(json.dumps({'local_providers': {'agent': str(mock)}}))
    (tmp / 'aggregate/.watane-dev.json').write_text(json.dumps({'local_providers': {'attitudes': str(tmp / 'attitudes')}}))
    response = json.loads(command('watane-dev', 'serve', '--json', '--dir', str(tmp / 'aggregate')).splitlines()[-1])
    if not response['ok']:
        raise RuntimeError(response)
    return response['result']


def page(preview, package, name, args, expect_error=False):
    port = preview['mcp']['url'].split(':')[2].split('/')[0]
    url = next(p['url'] for p in preview['pages'] if urlparse(p['url']).hostname.split('.')[0] == package)
    request = urllib.request.Request('http://localhost:' + port + '/call',
        json.dumps({'fn': name, 'args': args}).encode(),
        headers={'Host': urlparse(url).netloc, 'Origin': url.rstrip('/'),
                 'Content-Type': 'application/json'})
    response = json.load(urllib.request.urlopen(request))
    key = 'err' if expect_error else 'ok'
    assert key in response['value'], response
    return response['value'][key]


def mcp(preview, name, args=None):
    request = urllib.request.Request(preview['mcp']['url'], json.dumps({
        'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call',
        'params': {'name': 'aggregate-probe_probe_' + name, 'arguments': args or {}}
    }).encode(), headers={'Authorization': 'Bearer ' + preview['mcp']['token'],
                         'Content-Type': 'application/json'})
    response = json.load(urllib.request.urlopen(request))
    assert 'error' not in response and not response['result'].get('isError'), response
    value = response['result']['content'][0]['text']
    try:
        return json.loads(value)
    except json.JSONDecodeError:
        return value


def main():
    from playwright.sync_api import sync_playwright
    with tempfile.TemporaryDirectory(prefix='s243-role-') as directory:
        tmp = Path(directory)
        preview = None
        try:
            preview = setup_preview(tmp)
            assert mcp(preview, 'role-declare') is True
            page(preview, 'attitudes', 'owner.approve', {'space': SPACE, 'identity': IDENTITY,
                 'reads': [ITEM, WORK, SCORE], 'writes': [ITEM, SCORE]})
            assert page(preview, 'attitudes', 'owner.enable-role', {'space': SPACE,
                'identity': IDENTITY, 'name': 'rater', 'enabled': True}, expect_error=True) == 'not_granted'
            page(preview, 'attitudes', 'owner.approve', {'space': SPACE, 'identity': IDENTITY,
                 'reads': [ITEM, WORK, SCORE], 'writes': [ITEM, WORK, SCORE]})
            item = mcp(preview, 'role-item', {'space': SPACE})
            assert item.startswith(ITEM + ':'), item
            created = page(preview, 'attitudes', 'api.get', {'id': item})
            assert created['kind'] == CASSETTE['subject']['kind']
            assert created['title'] == CASSETTE['subject']['title']
            assert created['body'] == 'Rate this fixture.', created
            # S250: the session sees the item's stored type, title and body, never its id or attitudes.
            ask = json.dumps({'type': created['kind'], 'title': created['title'],
                              'body': created['body'], 'refs': []}, sort_keys=True, separators=(',', ':'))
            subject = ask
            answer = json.dumps([{'type': 'text', 'text': json.dumps(CASSETTE['answer'], separators=(',', ':'))}], separators=(',', ':'))
            page(preview, 'agent', 'script.install', {'profile': CASSETTE['profile'],
                 'subject': subject, 'answer': answer, 'failed': False})
            page(preview, 'agent', 'script.allow', {'client': 'local/other-probe',
                 'profile': CASSETTE['profile']})
            # S500 / #128: a profile the agent layer has not allowed is refused
            # without a session; after allow, this same item succeeds as mock-1.
            page(preview, 'attitudes', 'owner.enable-role', {'space': SPACE,
                'identity': IDENTITY, 'name': 'rater', 'enabled': True})
            unallowed = mcp(preview, 'role-turn', {'space': SPACE, 'item': item})
            assert unallowed == 'error:refused', unallowed  # F-WRK-4: agent layer consent is required.
            assert mcp(preview, 'role-turn-detailed', {'space': SPACE, 'item': item}) == 'error:refused'  # S561 AC2 / F-WRK-4: detailed consent refusal stays distinct from claim-held.
            assert all(claim['item'] != item for claim in page(preview, 'attitudes', 'api.claims', {'space': SPACE}))
            page(preview, 'attitudes', 'owner.enable-role', {'space': SPACE,
                'identity': IDENTITY, 'name': 'rater', 'enabled': False})
            page(preview, 'agent', 'script.allow', {'client': 'local/attitudes', 'profile': CASSETTE['profile']})
            browser_claim_item = mcp(preview, 'role-item', {'space': SPACE})
            with sync_playwright() as playwright:
                local_chromium = Path('/usr/bin/chromium')
                browser = playwright.chromium.launch(
                    executable_path=str(local_chromium) if local_chromium.is_file() else None,
                    args=['--no-sandbox'] if local_chromium.is_file() else [],
                )
                try:
                    browser_page = browser.new_page()
                    # F-SAF-2: the installed page and its claim/demo path stay on the local host.
                    remote_requests = []
                    def is_local(url):
                        host = urlparse(url).hostname or ''
                        return host.endswith('.localhost') or host in {'localhost', '127.0.0.1'} or url.startswith('data:')
                    def local_only(route):
                        if not is_local(route.request.url):
                            remote_requests.append(route.request.url)
                            route.abort()
                        else:
                            route.continue_()
                    browser_page.route('**/*', local_only)
                    # S394 (#104, S387 R1.2): route() does not see WebSockets; record every remote one too.
                    browser_page.on('websocket', lambda socket: None if is_local(socket.url) else remote_requests.append(socket.url))
                    owner_url = next(p['url'] for p in preview['pages'] if urlparse(p['url']).hostname.split('.')[0] == 'attitudes')
                    browser_page.goto(owner_url)
                    # S394 (S387 R1.2): the host's CSP refuses a remote WebSocket before it connects,
                    # and the listener above would record one that got through.
                    # S420 (#110): only the CSP refusal itself passes; a constructor error or silence fails.
                    violation = browser_page.evaluate('''() => new Promise(done => {
                      const url = 'ws://127.0.0.2:9/s394';
                      document.addEventListener('securitypolicyviolation', event =>
                        done({ directive: event.effectiveDirective, blocked: event.blockedURI }), { once: true });
                      // A constructor error alone proves nothing: keep waiting for the violation event.
                      let thrown = null;
                      try { new WebSocket(url); } catch (error) { thrown = String(error); }
                      setTimeout(() => done({ directive: 'none', thrown }), 2000); })''')
                    assert violation['directive'] == 'connect-src', f'WebSocket was not refused by CSP connect-src: {violation}'
                    assert violation['blocked'].startswith('ws://127.0.0.2:9'), violation
                    browser_page.wait_for_timeout(100)
                    assert not remote_requests, remote_requests
                    # S311 r2 D2.1: the opened legend reads as mark, name and meaning on normal lines above 480 px.
                    browser_page.get_by_role('button', name='How to read this').click()
                    for scheme in ('light', 'dark'):
                        browser_page.emulate_media(color_scheme=scheme)
                        for width in (1280, 768):
                            browser_page.set_viewport_size({'width': width, 'height': 800})
                            legend = browser_page.evaluate('''() => {
                              const panel = document.querySelector('.kit-legend-panel');
                              const entries = Array.from(panel.querySelectorAll('.kit-legend-entry'));
                              const box = element => { const b = element.getBoundingClientRect(); return [b.top, b.bottom, b.width]; };
                              return { panel: box(panel), entries: entries.map(box),
                                meanings: entries.map(entry => box(entry.querySelector('dd'))[2]),
                                lines: entries.map(entry => box(entry.querySelector('dd'))[1] - box(entry.querySelector('dd'))[0]) };
                            }''')
                            assert len(legend['entries']) >= 4, legend
                            assert min(legend['meanings']) >= 200, (scheme, width, legend)
                            assert max(legend['lines']) <= 80, (scheme, width, legend)
                            assert all(below[0] >= above[1] - 1 for above, below in zip(legend['entries'], legend['entries'][1:])), (scheme, width, legend)
                            assert legend['panel'][1] - legend['panel'][0] <= 120 * len(legend['entries']), (scheme, width, legend)
                    browser_page.emulate_media(color_scheme='light')
                    browser_page.get_by_role('button', name='How to read this').click()
                    # S311 r3 F3.1: move the pointer off the legend button and let its 150ms colour transition end, so the neutral colour is not its hover colour.
                    browser_page.mouse.move(0, 0)
                    browser_page.wait_for_function('''() => { const button = document.querySelector('.kit-legend-toggle');
                      return !button.matches(':hover') && button.getAnimations().length === 0; }''')
                    browser_page.set_viewport_size({'width': 375, 'height': 800})
                    visual = browser_page.evaluate('''() => {
                      const button = getComputedStyle(document.querySelector('button:not(.pri)'));
                      const card = getComputedStyle(document.querySelector('.demo-card'));
                      const primary = getComputedStyle(document.querySelector('button.pri'));
                      return { button: [button.backgroundColor, button.borderRadius, button.minHeight, button.fontSize],
                        primary: primary.backgroundColor, primaries: document.querySelectorAll('button.pri').length,
                        card: [card.borderColor, card.borderRadius, card.backdropFilter.includes('blur'), card.boxShadow.includes('inset')],
                        font: getComputedStyle(document.body).fontFamily.split(',')[0],
                        pageWidth: document.documentElement.scrollWidth, viewportWidth: innerWidth };
                    }''')
                    # S262: Drift. Neutral button 8px, at least 32px high; one accent primary in the page (r1 F1.1); glass card 12px, lit edge.
                    assert visual['button'] == ['rgb(255, 255, 255)', '8px', '36px', '14px'], visual
                    assert visual['primary'] == 'rgb(51, 70, 240)', visual
                    assert visual['primaries'] == 1, visual
                    assert visual['card'] == ['rgba(0, 0, 0, 0)', '12px', True, True], visual
                    assert visual['font'] == 'Geist', visual
                    assert visual['pageWidth'] <= visual['viewportWidth'], visual
                    browser_page.locator('#space').fill(SPACE)
                    browser_page.get_by_role('button', name='Load space').click()
                    browser_page.get_by_text('Load space before taking action.').wait_for(state='hidden')
                    assert browser_page.locator('.kit-table-scroll table').count() == 0
                    loaded_width = browser_page.evaluate('''() => ({ page: document.documentElement.scrollWidth, viewport: innerWidth })''')
                    assert loaded_width['page'] <= loaded_width['viewport'], loaded_width
                    assert browser_page.locator('button.pri').count() <= 1
                    browser_page.get_by_role('button', name='Mark as demo').click()
                    browser_page.get_by_role('button', name='Unmark demo').wait_for()
                    # S293: role rows keep the same DOM control through an action and its host changed event.
                    browser_page.get_by_role('button', name='Enable role').click()
                    browser_page.get_by_role('button', name='Disable role').wait_for()
                    browser_page.get_by_role('status').filter(has_text='Enabled role').wait_for()
                    assert browser_page.evaluate('document.activeElement?.textContent?.trim()') == 'Disable role'
                    browser_page.locator('#cassette').set_input_files(str(ROLE / 'cassette.json'))
                    browser_page.locator('#demo-item').fill(browser_claim_item)
                    browser_page.locator('.kit-worklist button').click()
                    browser_page.get_by_role('status').filter(has_text='Taken').wait_for()
                    assert browser_page.locator('.kit-worklist button').inner_text() == 'Taken'
                    browser_page.locator('#demo-item').fill(item)
                    browser_page.get_by_role('button', name='Replay cassette').click()
                    browser_page.get_by_role('status').filter(has_text='Replayed').wait_for()
                    assert browser_page.get_by_role('alert').count() == 0, browser_page.get_by_role('alert').all_text_contents()
                    # S311: the replayed attitude reaches the inside view and the attitude list through the changed event.
                    listed = browser_page.locator('.attitude-list > li')
                    listed.first.wait_for()
                    assert listed.count() == 1 and 'Agent voice' in listed.first.inner_text(), listed.all_inner_texts()
                    score_node = browser_page.locator(f'button[data-node="kind:{SCORE}"]')
                    assert 'rating.score: 1' in score_node.inner_text() or score_node.locator('.kit-sr').inner_text() == 'rating.score: 1'
                    score_node.focus()
                    browser_page.keyboard.press('Enter')
                    browser_page.locator('.node-detail tbody tr').first.wait_for()
                    assert browser_page.locator('.node-detail tbody tr').count() == 1
                    assert score_node.get_attribute('aria-pressed') == 'true'
                    # S311-1 ac5: Space selects too, and at 375 px the layers stack vertically.
                    space_node = browser_page.locator('button[data-node="space"]')
                    space_node.focus()
                    browser_page.keyboard.press('Space')
                    browser_page.wait_for_function('document.querySelector(\'button[data-node="space"]\').getAttribute("aria-pressed") === "true"')
                    assert score_node.get_attribute('aria-pressed') == 'false'
                    layers = browser_page.evaluate('''() => Array.from(document.querySelectorAll('.space-view .kit-layer'))
                      .map(layer => { const box = layer.getBoundingClientRect(); return [box.top, box.bottom, box.left, box.right]; })''')
                    assert len(layers) >= 2, layers
                    assert all(below[0] >= above[1] - 1 for above, below in zip(layers, layers[1:])), layers
                    assert all(layer[2] >= 0 and layer[3] <= 375 for layer in layers), layers
                    narrow = browser_page.evaluate('() => ({ page: document.documentElement.scrollWidth, viewport: innerWidth })')
                    assert narrow['page'] <= narrow['viewport'], narrow
                    assert not remote_requests, remote_requests
                finally:
                    browser.close()
            rows = mcp(preview, 'role-current', {'space': SPACE, 'item': item})
            assert rows == [{'value': CASSETTE['answer'], 'source': 'recorded',
                'voice': f'agent:{IDENTITY}/rater/fixture-rater', 'state': 'stated',
                'basis': 'assessment'}], rows  # ac1: seeded cassette has recorded provenance
            assert [claim['item'] for claim in page(preview, 'attitudes', 'api.claims', {'space': SPACE})] == [browser_claim_item]
            page(preview, 'attitudes', 'owner.enable-role', {'space': SPACE,
                'identity': IDENTITY, 'name': 'rater', 'enabled': True})
            person_item = mcp(preview, 'role-item', {'space': SPACE})
            page(preview, 'attitudes', 'api.claim', {'space': SPACE, 'worklist': WORK,
                 'item': person_item, 'ttl': 60_000})
            # S536 AC1 / F-WRK-3 (claim store only): a person
            # and role use the same C1 worklist kind; the person's claim blocks the role.
            assert mcp(preview, 'role-turn', {'space': SPACE, 'item': person_item}) == 'error:refused'
            page(preview, 'agent', 'script.hold', {'profile': CASSETTE['profile'], 'subject': subject})
            with ThreadPoolExecutor(max_workers=1) as pool:
                turn = pool.submit(mcp, preview, 'role-turn', {'space': SPACE, 'item': item})
                try:
                    for _ in range(100):
                        claims = page(preview, 'attitudes', 'api.claims', {'space': SPACE})
                        if any(claim['item'] == item for claim in claims):
                            break
                        time.sleep(0.05)
                    assert any(claim['item'] == item for claim in claims), claims
                    assert next(claim for claim in claims if claim['item'] == item)['worklist'] == WORK  # S536 AC1 / F-WRK-3: claim store only
                    assert page(preview, 'attitudes', 'api.claim', {'space': SPACE, 'worklist': WORK,
                        'item': item, 'ttl': 60_000}, expect_error=True) == 'already_claimed'
                    assert mcp(preview, 'role-turn-detailed', {'space': SPACE, 'item': item}) == 'error:claim-held'  # S533 AC1 / F-WRK-3 / F-WRK-4
                    assert mcp(preview, 'role-turn', {'space': SPACE, 'item': item}) == 'error:refused'  # F-WRK-4 legacy mapping
                    assert [c['item'] for c in page(preview, 'attitudes', 'api.claims', {'space': SPACE})].count(item) == 1
                finally:
                    page(preview, 'agent', 'script.release', {'profile': CASSETTE['profile'], 'subject': subject})
                completed = turn.result(timeout=20)
            assert completed and not completed.startswith('error:'), completed  # F-WRK-4: one awaited turn yields its attitude.
            rows = mcp(preview, 'role-current', {'space': SPACE, 'item': item})
            assert rows == [{'value': CASSETTE['answer'], 'source': 'session:mock-1',
                'voice': f'agent:{IDENTITY}/rater/fixture-rater', 'state': 'stated',
                'basis': 'assessment'}], rows  # S493 AC1: one C5 answer became an attitude
            assert all(claim['item'] != item for claim in page(preview, 'attitudes', 'api.claims', {'space': SPACE}))
            second = mcp(preview, 'role-item', {'space': SPACE})
            page(preview, 'agent', 'script.hold', {'profile': CASSETTE['profile'], 'subject': subject})
            with ThreadPoolExecutor(max_workers=1) as pool:
                turn = pool.submit(mcp, preview, 'role-turn', {'space': SPACE, 'item': second})
                try:
                    for _ in range(100):
                        claims = page(preview, 'attitudes', 'api.claims', {'space': SPACE})
                        if any(claim['item'] == second for claim in claims):
                            break
                        time.sleep(0.05)
                    assert any(claim['item'] == second for claim in claims), claims
                    page(preview, 'attitudes', 'owner.enable-role', {'space': SPACE,
                        'identity': IDENTITY, 'name': 'rater', 'enabled': False})
                finally:
                    page(preview, 'agent', 'script.release', {'profile': CASSETTE['profile'], 'subject': subject})
                assert turn.result(timeout=20) == 'error:refused'
            assert all(claim['item'] != second for claim in page(preview, 'attitudes', 'api.claims', {'space': SPACE}))
            # F-WRK-4: disabling the role releases its claim and lets a person take the next item.
            available = mcp(preview, 'role-item', {'space': SPACE})
            assert mcp(preview, 'role-turn', {'space': SPACE, 'item': available}) == 'error:refused'
            assert mcp(preview, 'role-turn-detailed', {'space': SPACE, 'item': available}) == 'error:refused'  # S572 AC1 / F-WRK-4: disabled role refuses the detailed turn too.
            page(preview, 'attitudes', 'api.claim', {'space': SPACE, 'worklist': WORK,
                 'item': available, 'ttl': 60_000})
            # S493 AC1 and AC2: C5 unavailable and failed remain distinct, and neither leaves a claim.
            page(preview, 'attitudes', 'owner.enable-role', {'space': SPACE,
                'identity': IDENTITY, 'name': 'rater', 'enabled': True})
            outage_item = mcp(preview, 'role-item', {'space': SPACE})
            page(preview, 'agent', 'script.outage', {'profile': CASSETTE['profile'], 'subject': subject})
            assert mcp(preview, 'role-turn', {'space': SPACE, 'item': outage_item}) == 'error:unavailable'  # F-WRK-4
            assert mcp(preview, 'role-turn-detailed', {'space': SPACE, 'item': outage_item}) == 'error:unavailable'  # S561 r1 P1.2 / F-WRK-4
            assert all(claim['item'] != outage_item for claim in page(preview, 'attitudes', 'api.claims', {'space': SPACE}))
            page(preview, 'agent', 'script.install', {'profile': CASSETTE['profile'],
                 'subject': subject, 'answer': answer, 'failed': True})
            failed_item = mcp(preview, 'role-item', {'space': SPACE})
            assert mcp(preview, 'role-turn', {'space': SPACE, 'item': failed_item}) == 'error:failed'  # F-WRK-4
            assert mcp(preview, 'role-turn-detailed', {'space': SPACE, 'item': failed_item}) == 'error:failed'  # S572 AC1 / F-WRK-4: C5 failure remains distinct.
            assert all(claim['item'] != failed_item for claim in page(preview, 'attitudes', 'api.claims', {'space': SPACE}))
            # S540 AC1 / F-WRK-4: completed turns free their sessions.
            page(preview, 'agent', 'script.install', {'profile': CASSETTE['profile'],
                 'subject': subject, 'answer': answer, 'failed': False})
            for attempt in range(70):
                cap_item = mcp(preview, 'role-item', {'space': SPACE})
                call = 'role-turn-detailed' if attempt % 2 else 'role-turn'
                result = mcp(preview, call, {'space': SPACE, 'item': cap_item})
                assert result and not result.startswith('error:'), (attempt, result)
                assert mcp(preview, 'role-current', {'space': SPACE, 'item': cap_item})[0]['source'].startswith('session:')
            # S540 AC2 / F-WRK-4: the fixture polls 64 held role turns
            # inside one call, then checks the 65th against the live cap.
            page(preview, 'agent', 'script.hold', {'profile': CASSETTE['profile'], 'subject': subject})
            try:
                cap_result = mcp(preview, 'role-cap-held', {'space': SPACE})
                assert cap_result == 'session-limit', cap_result  # S561 AC2 / F-WRK-4: detailed session-limit and legacy unavailable at the held cap.
            finally:
                page(preview, 'agent', 'script.release', {'profile': CASSETTE['profile'], 'subject': subject})
            # S540 r1 P1.2 / F-WRK-4: dropped C5 sessions no longer occupy
            # the cap once their running turns settle.
            after_held = mcp(preview, 'role-item', {'space': SPACE})
            resumed = mcp(preview, 'role-turn-detailed', {'space': SPACE, 'item': after_held})
            assert resumed and not resumed.startswith('error:'), resumed
            # S545 AC1 / F-WRK-4: failed C5 turns return no session id to
            # attitudes, yet an ordinary turn after 64 failures still fits.
            page(preview, 'agent', 'script.install', {'profile': CASSETTE['profile'],
                 'subject': subject, 'answer': answer, 'failed': True})
            for _ in range(64):
                failed_cap_item = mcp(preview, 'role-item', {'space': SPACE})
                assert mcp(preview, 'role-turn-detailed', {'space': SPACE,
                    'item': failed_cap_item}) == 'error:failed'
            page(preview, 'agent', 'script.install', {'profile': CASSETTE['profile'],
                 'subject': subject, 'answer': answer, 'failed': False})
            after_failed = mcp(preview, 'role-item', {'space': SPACE})
            result = mcp(preview, 'role-turn-detailed', {'space': SPACE, 'item': after_failed})
            assert result and not result.startswith('error:'), result
            assert mcp(preview, 'role-current', {'space': SPACE, 'item': after_failed})[0]['source'].startswith('session:')  # S545 r1 P1.7 / F-WRK-4
            # S507 AC1 / F-WRK-3 / F-WRK-4: run the dropped-turn probe after
            # the held-cap probe; its unsettled C5 session can hang the cap replay.
            dropped_item = mcp(preview, 'role-item', {'space': SPACE})
            page(preview, 'agent', 'script.hold', {'profile': CASSETTE['profile'], 'subject': subject})
            assert mcp(preview, 'turn-dropped', {'space': SPACE, 'item': dropped_item}) == 'dropped'
            claims = page(preview, 'attitudes', 'api.claims', {'space': SPACE})
            page(preview, 'agent', 'script.release', {'profile': CASSETTE['profile'], 'subject': subject})
            retry = mcp(preview, 'role-turn', {'space': SPACE, 'item': dropped_item})
            assert all(claim['item'] != dropped_item for claim in claims), (claims, retry)
            assert retry and not retry.startswith('error:'), retry  # S565 AC1 / F-WRK-4: retry must settle with a real result
            # F3.1 / F-WRK-4: a grant lost while C5 waits, or absent on entry,
            # is a refusal for both role-turn interfaces.
            withdrawn_item = mcp(preview, 'role-item', {'space': SPACE})
            page(preview, 'agent', 'script.hold', {'profile': CASSETTE['profile'], 'subject': subject})
            with ThreadPoolExecutor(max_workers=1) as pool:
                turn = pool.submit(mcp, preview, 'role-turn-detailed', {'space': SPACE, 'item': withdrawn_item})
                try:
                    for _ in range(100):
                        claims = page(preview, 'attitudes', 'api.claims', {'space': SPACE})
                        if any(claim['item'] == withdrawn_item for claim in claims):
                            break
                        time.sleep(0.05)
                    assert any(claim['item'] == withdrawn_item for claim in claims), claims
                    page(preview, 'attitudes', 'owner.withdraw', {'space': SPACE, 'identity': IDENTITY})
                finally:
                    page(preview, 'agent', 'script.release', {'profile': CASSETTE['profile'], 'subject': subject})
                assert turn.result(timeout=20) == 'error:refused'
            assert mcp(preview, 'role-turn', {'space': SPACE, 'item': withdrawn_item}) == 'error:refused'
            assert mcp(preview, 'role-turn-detailed', {'space': SPACE, 'item': withdrawn_item}) == 'error:refused'
            print('role mock: recorded cassette and one-call C5 turn passed')
        finally:
            if preview is not None:
                command('watane-dev', 'serve', '--stop', '--dir', str(tmp / 'aggregate'))


if __name__ == '__main__':
    if len(sys.argv) == 3 and sys.argv[1] == '--prepare':
        mock = mock_source(Path(sys.argv[2]))
        (ROOT / '.watane-dev.json').write_text(json.dumps({'local_providers': {'agent': str(mock)}}))
        print(mock)
    else:
        main()
