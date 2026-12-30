"""Served S648 checks against live watane releases (TECHNICAL 10; F-SAF-1)."""
import json
import os
import signal
import subprocess
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RUNNER = ROOT / 'runner/target/debug/attitudes-release-runner'
CONSUMER = ROOT / 'tests/fixtures/s648/consumer'
AGENT = Path(os.environ.get('AGENT_MOCK_DIR', ROOT.parent / 'agentic-harness/mock'))


def start(mode, folders):
    process = subprocess.Popen([str(RUNNER), '--identity', mode, *map(str, folders)], cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    line = process.stdout.readline()
    if not line:
        raise RuntimeError(f'runner exited: {process.stderr.read()}')
    return process, json.loads(line)


def stop(process):
    process.send_signal(signal.SIGTERM)
    try:
        process.communicate(timeout=10)
    except subprocess.TimeoutExpired:
        process.kill()
        process.communicate()
        raise
    assert process.returncode == 0, process.returncode


def call(ready, mod, fn, args):
    port = ready['port']
    origin = mod['url'].rstrip('/')
    request = urllib.request.Request(f'http://127.0.0.1:{port}/call', json.dumps({'fn': fn, 'args': args}).encode(), headers={
        'Host': f"{mod['local']}.localhost:{port}", 'Origin': origin, 'Content-Type': 'application/json'})
    return json.load(urllib.request.urlopen(request))['value']


def ok(ready, mod, fn, args):
    value = call(ready, mod, fn, args)
    assert 'ok' in value, value
    return value['ok']


def check(mode, consumers):
    process, ready = start(mode, [AGENT, ROOT] + [CONSUMER] * consumers)
    try:
        mods = ready['mods']
        assert len(mods) == consumers + 2, mods
        owner = mods[1]
        # F-SAF-1: the host supplies the exact local or publisher identity to every mod.
        key = owner['identity'].split('/')[0]
        assert (key == 'local') == (mode == 'local'), mods
        assert ok(ready, owner, 'owner.access', {'space': 's648'}) == []
        response = urllib.request.urlopen(urllib.request.Request(f"http://127.0.0.1:{ready['port']}/", headers={'Host': f"{owner['local']}.localhost:{ready['port']}"}))
        assert response.status == 200 and b'<html' in response.read().lower()
        # F-APP-1: the actual served page mounts under a published Host name.
        from playwright.sync_api import sync_playwright
        with sync_playwright() as playwright:
            system_chromium = Path('/usr/bin/chromium')
            browser = playwright.chromium.launch(executable_path=str(system_chromium) if system_chromium.is_file() else None, args=['--no-sandbox', '--host-resolver-rules=MAP *.localhost 127.0.0.1'])
            try:
                page = browser.new_page()
                page.goto(owner['url'])
                page.get_by_role('heading', name='Attitudes', exact=True).wait_for()
            finally:
                browser.close()
        for consumer in mods[2:]:
            identity = consumer['identity']
            assert call(ready, consumer, 'probe.identity', {}) == identity
            assert call(ready, consumer, 'probe.declare', {}) == 'ok'
            kinds = [f'{identity}#subject.item', f'{identity}#rating.score', f'{identity}#rating.todo']
            access = ok(ready, owner, 'owner.access', {'space': 's648'})
            assert any(row['identity'] == identity and row['declared-writes'] == sorted(kinds) for row in access), access
            ok(ready, owner, 'owner.approve', {'space': 's648', 'identity': identity, 'reads': kinds, 'writes': kinds})
            result = call(ready, consumer, 'probe.round-trip', {'space': 's648'})
            assert result.startswith(kinds[0] + ':') and '|a:' in result, result
            subject = result.split('|')[0]
            # F-AGT-2: a published consumer's draft is confirmed by the owner page.
            draft = call(ready, consumer, 'probe.draft', {'space': 's648', 'subject': subject})
            assert draft.startswith('a:'), draft
            drafts = ok(ready, owner, 'api.drafts', {'space': 's648'})
            assert draft in {row['id'] for row in drafts}, drafts
            ok(ready, owner, 'owner.confirm', {'space': 's648', 'decisions': [
                {'id': draft, 'action': 'confirm', 'value': [8]}]})
            current = ok(ready, owner, 'api.current', {'space': 's648', 'kinds': [kinds[1]], 'subjects': [subject]})
            confirmed = next(row for row in current if row['voice'] == 'self')
            assert confirmed['value'] == [8] and confirmed['prov']['capability'] == identity, confirmed
            ok(ready, owner, 'owner.retract', {'space': 's648', 'id': confirmed['id']})
            current = ok(ready, owner, 'api.current', {'space': 's648', 'kinds': [kinds[1]], 'subjects': [subject]})
            assert all(row['voice'] != 'self' for row in current), current
            assert call(ready, consumer, 'probe.role-declare', {}) == 'ok'
            demo = f's648-demo-{consumer["local"]}'
            ok(ready, owner, 'owner.demo-space', {'space': demo, 'enabled': True})
            ok(ready, owner, 'owner.approve', {'space': demo, 'identity': identity, 'reads': kinds, 'writes': kinds})
            ok(ready, owner, 'owner.enable-role', {'space': demo, 'identity': identity, 'name': 'rater', 'enabled': True})
            item = call(ready, consumer, 'probe.make-item', {'space': demo})
            assert item.startswith(kinds[0] + ':'), item
            # F-SHW-1: the capability replay remains recorded under its published identity.
            replayed = call(ready, consumer, 'probe.replay', {'space': demo, 'item': item})
            assert replayed.startswith('a:'), replayed
            replay_rows = ok(ready, owner, 'api.current', {'space': demo, 'kinds': [kinds[1]], 'subjects': [item]})
            assert len(replay_rows) == 1 and replay_rows[0]['prov']['source'] == 'recorded', replay_rows
            # F-AGT-1: a scripted mock answers a published role turn in the consumer's voice.
            turn_space = f's648-turn-{consumer["local"]}'
            ok(ready, owner, 'owner.approve', {'space': turn_space, 'identity': identity, 'reads': kinds, 'writes': kinds})
            ok(ready, owner, 'owner.enable-role', {'space': turn_space, 'identity': identity, 'name': 'rater', 'enabled': True})
            turn_item = call(ready, consumer, 'probe.make-item', {'space': turn_space})
            ask = json.dumps({'body': '', 'refs': [], 'title': 'S648 item', 'type': kinds[0]}, sort_keys=True, separators=(',', ':'))
            answer = json.dumps([{'type': 'text', 'text': json.dumps([41])}], separators=(',', ':'))
            ok(ready, mods[0], 'script.install', {'profile': 'fixture-rater', 'subject': ask, 'answer': answer, 'failed': False})
            ok(ready, mods[0], 'script.allow', {'client': owner['identity'], 'profile': 'fixture-rater'})
            turned = call(ready, consumer, 'probe.role-turn', {'space': turn_space, 'item': turn_item})
            assert turned.startswith('a:'), turned
            turn_rows = ok(ready, owner, 'api.current', {'space': turn_space, 'kinds': [kinds[1]], 'subjects': [turn_item]})
            assert len(turn_rows) == 1 and turn_rows[0]['voice'] == f'agent:{identity}/rater/fixture-rater', turn_rows
            assert call(ready, consumer, 'probe.foreign-kind', {}) == 'kind_not_owned'
        publishers = {mod['identity'].split('/')[0] for mod in mods}
        assert len(publishers) == (len(mods) if mode == 'per-mod' else 1), mods
        if consumers == 2:
            assert mods[2]['identity'] != mods[3]['identity']
            assert mods[2]['local'] != mods[3]['local']
        print(f'{mode}: ' + ', '.join(mod['identity'] for mod in mods))
    finally:
        stop(process)


if __name__ == '__main__':
    check('local', 1)
    check('shared', 1)
    check('per-mod', 2)
