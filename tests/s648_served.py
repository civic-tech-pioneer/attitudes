"""Served S648 checks against live watane releases (TECHNICAL 10; F-SAF-1)."""
import json
import os
import signal
import subprocess
import shutil
import tempfile
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
RUNNER = ROOT / 'runner/target/debug/attitudes-release-runner'
CONSUMER = ROOT / 'tests/fixtures/s648/consumer'
OWNER_PROBE = ROOT / 'tests/fixtures/s661/owner-refusals'
AGENT = Path(os.environ.get('AGENT_MOCK_DIR', ROOT.parent / 'agentic-harness/mock'))


def start(mode, folders, home=None):
    args = [str(RUNNER), '--identity', mode]
    if mode == 'per-mod':
        args.append('--pick-providers')
    if home is not None:
        args += ['--home', str(home)]
    process = subprocess.Popen([*args, *map(str, folders)], cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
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
    process, ready = start(mode, [AGENT, ROOT] + [CONSUMER] * consumers + [OWNER_PROBE])
    try:
        mods = ready['mods']
        assert len(mods) == consumers + 3, mods
        owner = next(mod for mod in mods if mod['local'] == 'attitudes')
        agent = next(mod for mod in mods if mod['local'] == 'agent')
        probes = [mod for mod in mods if mod['local'].startswith('s648-probe')]
        owner_probe = next(mod for mod in mods if mod['local'] == 's661-owner-probe')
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
        assert call(ready, owner_probe, 'probe.owner-refusals', {}) == ['owner_only', 'owner_only']
        for index, consumer in enumerate(probes):
            identity = consumer['identity']
            assert call(ready, consumer, 'probe.identity', {}) == identity
            assert call(ready, consumer, 'probe.declare', {}) == 'ok'
            if index == 1:
                assert call(ready, consumer, 'probe.round-trip', {'space': 's648'}) == 'not_granted'
                assert call(ready, consumer, 'probe.write-kind', {'kind': f"{probes[0]['identity']}#rating.score"}) == 'kind_not_owned'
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
            assert next(row for row in ok(ready, owner, 'owner.draft-dates', {'space': 's648'}) if row['id'] == draft)['replaces-self'] is False
            ok(ready, owner, 'owner.confirm', {'space': 's648', 'decisions': [
                {'id': draft, 'action': 'confirm', 'value': [8]}]})
            current = ok(ready, owner, 'api.current', {'space': 's648', 'kinds': [kinds[1]], 'subjects': [subject]})
            confirmed = next(row for row in current if row['voice'] == 'self')
            assert confirmed['value'] == [8] and confirmed['prov']['capability'] == identity, confirmed
            replacement = call(ready, consumer, 'probe.draft', {'space': 's648', 'subject': subject})
            assert next(row for row in ok(ready, owner, 'owner.draft-dates', {'space': 's648'}) if row['id'] == replacement)['replaces-self'] is True
            assert call(ready, owner, 'owner.confirm', {'space': 's648', 'decisions': [
                {'id': replacement, 'action': 'confirm', 'value': None}]}) == {'err': 'self_statement_exists'}
            current = ok(ready, owner, 'api.current', {'space': 's648', 'kinds': [kinds[1]], 'subjects': [subject]})
            assert next(row for row in current if row['voice'] == 'self')['id'] == confirmed['id']
            ok(ready, owner, 'owner.confirm', {'space': 's648', 'decisions': [
                {'id': replacement, 'action': 'replace', 'value': [9]}]})
            current = ok(ready, owner, 'api.current', {'space': 's648', 'kinds': [kinds[1]], 'subjects': [subject]})
            replaced = next(row for row in current if row['voice'] == 'self')
            assert replaced['id'] != confirmed['id'] and replaced['value'] == [9]
            ok(ready, owner, 'owner.retract', {'space': 's648', 'id': replaced['id']})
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
            ok(ready, agent, 'script.install', {'profile': 'fixture-rater', 'subject': ask, 'answer': answer, 'failed': False})
            ok(ready, agent, 'script.allow', {'client': owner['identity'], 'profile': 'fixture-rater'})
            turned = call(ready, consumer, 'probe.role-turn', {'space': turn_space, 'item': turn_item})
            assert turned.startswith('a:'), turned
            turn_rows = ok(ready, owner, 'api.current', {'space': turn_space, 'kinds': [kinds[1]], 'subjects': [turn_item]})
            assert len(turn_rows) == 1 and turn_rows[0]['voice'] == f'agent:{identity}/rater/fixture-rater', turn_rows
            assert call(ready, consumer, 'probe.constant-declare', {}) == ('ok' if mode == 'local' else 'kind_not_owned')
            if mode != 'local':
                assert call(ready, consumer, 'probe.constant-round-trip', {'space': 's648'}) == 'not_declared'
            assert call(ready, consumer, 'probe.foreign-kind', {}) == 'kind_not_owned'
        publishers = {mod['identity'].split('/')[0] for mod in mods}
        assert len(publishers) == (len(mods) if mode == 'per-mod' else 1), mods
        if consumers == 2:
            assert probes[0]['identity'] != probes[1]['identity']
            assert probes[0]['local'] != probes[1]['local']
        print(f'{mode}: ' + ', '.join(mod['identity'] for mod in mods))
    finally:
        stop(process)


def check_kept_home(mode):
    with tempfile.TemporaryDirectory() as parent:
        home = Path(parent) / 'kept'
        newer = Path(parent) / 'consumer-newer'
        shutil.copytree(CONSUMER, newer, ignore=shutil.ignore_patterns('target'))
        manifest = newer / 'mod.toml'
        manifest.write_text(manifest.read_text().replace('Checks published identity against the live attitudes provider.', 'Checks a kept home after another build.'))
        first, ready = start(mode, [AGENT, ROOT, CONSUMER], home)
        try:
            owner = next(mod for mod in ready['mods'] if mod['local'] == 'attitudes')
            probe = next(mod for mod in ready['mods'] if mod['local'] == 's648-probe')
            assert probe['change'] == 'new', probe
            assert call(ready, probe, 'probe.declare', {}) == 'ok'
            kinds = [f"{probe['identity']}#{kind}" for kind in ('subject.item', 'rating.score', 'rating.todo')]
            ok(ready, owner, 'owner.approve', {'space': 's648-kept', 'identity': probe['identity'], 'reads': kinds, 'writes': kinds})
            written = call(ready, probe, 'probe.round-trip', {'space': 's648-kept'})
            assert '|a:' in written, written
            subject = written.split('|')[0]
        finally:
            stop(first)
        second, ready = start(mode, [AGENT, ROOT, newer], home)
        try:
            probe2 = next(mod for mod in ready['mods'] if mod['local'] == 's648-probe')
            assert probe2['identity'] == probe['identity'], (probe, probe2)
            assert probe2['change'] == 'update', probe2
            assert call(ready, probe2, 'probe.read-score', {'space': 's648-kept', 'subject': subject}) == 'ok'
        finally:
            stop(second)


if __name__ == '__main__':
    check('local', 1)
    check('shared', 1)
    check('per-mod', 2)
    check_kept_home('local')
    check_kept_home('shared')
