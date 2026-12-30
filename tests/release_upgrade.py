"""Upgrade a home from the published source (TECHNICAL 1; store TECHNICAL 7)."""
import json
import os
import subprocess
import tempfile
from pathlib import Path

from role_mock import copy_mod
from s648_served import AGENT, CONSUMER, ROOT, call, ok, start, stop

PUBLISHED = '16a2c0de5734a6125f17f0d3cbc0ae8819293ba7'
REPOSITORY = 'https://github.com/civic-tech-pioneer/attitudes.git'
CURRENT_PROBE = ROOT / 'tests/fixtures/release-upgrade/consumer'


def command(*args: str, cwd: Path | None = None) -> str:
    result = subprocess.run(args, cwd=cwd, text=True, capture_output=True, timeout=180, check=True)
    return result.stdout.strip()


def build_published(folder: Path) -> tuple[Path, Path]:
    source = folder / 'source'
    source.mkdir()
    command('git', 'init', '-q', cwd=source)
    command('git', 'fetch', '--depth', '1', '--no-tags', REPOSITORY, PUBLISHED, cwd=source)
    command('git', 'checkout', '-q', '--detach', 'FETCH_HEAD', cwd=source)
    assert command('git', 'rev-parse', 'HEAD', cwd=source) == PUBLISHED
    old = folder / 'published-attitudes'
    copy_mod(source, old)
    old_wit = (old / 'wit/attitudes.wit').read_bytes()
    consumer = old / 'tests/fixtures/consumer'
    assert old_wit.startswith(b'package mods:attitudes@0.2.0;\n')
    # F0.2: this consumer carries the actual published interface, not a later 0.2.0 copy.
    assert (consumer / 'wit/deps/attitudes/attitudes.wit').read_bytes() == old_wit
    (old / '.watane-dev.json').write_text(json.dumps({'local_providers': {'agent': str(AGENT)}}))
    command('watane-dev', 'test', '--dir', str(old))
    command('watane-dev', 'test', '--dir', str(consumer))
    return old, consumer


def mod(ready: dict, slug: str) -> dict:
    return next(row for row in ready['mods'] if row['local'] == slug)


def saved(ready: dict, owner: dict, space: str, subject: str, score: str, shared: str | None) -> dict:
    return {
        'access': ok(ready, owner, 'owner.access', {'space': space}),
        'current': ok(ready, owner, 'api.current', {'space': space, 'kinds': [score], 'subjects': [subject]}),
        'history': ok(ready, owner, 'api.history', {'space': space, 'kinds': [score], 'subjects': [subject]}),
        'drafts': ok(ready, owner, 'api.drafts', {'space': space}),
        'roles': ok(ready, owner, 'api.roles', {'space': space}),
        'spaces': ok(ready, owner, 'sharing.spaces', {}),
        'shared': ok(ready, owner, 'sharing.members', {'space': shared}) if shared else None,
    }


def page_allows_self(ready: dict, owner: dict, identity: str, space: str) -> None:
    from playwright.sync_api import sync_playwright
    with sync_playwright() as playwright:
        system_chromium = Path('/usr/bin/chromium')
        browser = playwright.chromium.launch(
            executable_path=str(system_chromium) if system_chromium.is_file() else None,
            args=['--no-sandbox', '--host-resolver-rules=MAP *.localhost 127.0.0.1'])
        try:
            page = browser.new_page()
            page.goto(owner['url'])
            page.get_by_role('heading', name='Attitudes', exact=True).wait_for()
            page.locator('#space').fill(space)
            page.get_by_role('button', name='Load space').click()
            row = page.locator('article').filter(has=page.get_by_role('heading', name=identity, exact=True))
            row.get_by_text('This mod can draft for you, but not state as you.').wait_for()
            row.get_by_role('button', name='Let it state as you').click()
            page.get_by_role('status').filter(has_text=f'Allowed {identity} to state as you in {space}.').wait_for()
        finally:
            browser.close()


def check_upgrade(mode: str, old: Path, old_consumer: Path, home: Path) -> None:
    space = f's654-published-{mode}'
    first, ready = start(mode, [AGENT, old, old_consumer, CONSUMER], home)
    try:
        owner = mod(ready, 'attitudes')
        old_probe = mod(ready, 'attitudes-consumer')
        probe = mod(ready, 's648-probe')
        assert owner['change'] == 'new', owner
        assert call(ready, old_probe, 'probe.ping', {}) is True
        assert isinstance(call(ready, old_probe, 'probe.c10-spaces', {}), list)
        assert call(ready, probe, 'probe.declare', {}) == 'ok'
        identity = probe['identity']
        kinds = [f'{identity}#{kind}' for kind in ('subject.item', 'rating.score', 'rating.todo')]
        ok(ready, owner, 'owner.approve', {'space': space, 'identity': identity, 'reads': kinds, 'writes': kinds})
        written = call(ready, probe, 'probe.round-trip', {'space': space})
        assert '|a:' in written, written
        subject = written.split('|')[0]
        confirmed = call(ready, probe, 'probe.draft', {'space': space, 'subject': subject})
        assert confirmed.startswith('a:'), confirmed
        ok(ready, owner, 'owner.confirm', {'space': space, 'decisions': [
            {'id': confirmed, 'action': 'confirm', 'value': [8]}]})
        pending = call(ready, probe, 'probe.draft', {'space': space, 'subject': subject})
        assert pending.startswith('a:') and pending != confirmed, pending
        assert call(ready, probe, 'probe.role-declare', {}) == 'ok'
        ok(ready, owner, 'owner.enable-role', {'space': space, 'identity': identity, 'name': 'rater', 'enabled': True})
        shared = ok(ready, owner, 'owner.create-shared', {
            'title': 'S654 upgrade', 'nonce': '00112233445566778899aabbccddeeff', 'members': []})
        before = saved(ready, owner, space, subject, kinds[1], shared)
        assert any(row['voice'] == f'agent:{identity}' for row in before['current']), before['current']
        assert any(row['voice'] == 'self' and row['value'] == [8] for row in before['current']), before['current']
        assert any(row['id'] == pending for row in before['drafts']), before['drafts']
        assert any(row['name'] == 'rater' and row['enabled'] for row in before['roles']), before['roles']
        assert shared in before['spaces'] and before['shared']['space'] == shared, before
    finally:
        stop(first)

    second, ready = start(mode, [AGENT, ROOT, old_consumer, CURRENT_PROBE], home)
    try:
        owner2 = mod(ready, 'attitudes')
        old_probe2 = mod(ready, 'attitudes-consumer')
        probe2 = mod(ready, 's648-probe')
        assert owner2['identity'] == owner['identity'] and owner2['change'] == 'update', (owner, owner2)
        assert old_probe2['identity'] == old_probe['identity'], (old_probe, old_probe2)
        assert probe2['identity'] == identity, (probe, probe2)
        assert call(ready, old_probe2, 'probe.ping', {}) is True
        assert isinstance(call(ready, old_probe2, 'probe.c10-spaces', {}), list)
        assert saved(ready, owner2, space, subject, kinds[1], shared) == before
        # F-AGT-6: an approval written by 0.2.0 gives no consent to the new self path.
        assert identity not in ok(ready, owner2, 'owner.self-state-access', {'space': space})
        assert call(ready, probe2, 'probe.self-state', {'space': space, 'subject': subject}) == 'error:self_state_not_granted'
        page_allows_self(ready, owner2, identity, space)
        assert identity in ok(ready, owner2, 'owner.self-state-access', {'space': space})
        stated = call(ready, probe2, 'probe.self-state', {'space': space, 'subject': subject})
        assert stated.startswith('a:'), stated
        current = ok(ready, owner2, 'api.current', {'space': space, 'kinds': [kinds[1]], 'subjects': [subject]})
        assert any(row['id'] == stated and row['voice'] == 'self' for row in current), current
    finally:
        stop(second)


def main() -> None:
    assert os.environ.get('AGENT_MOCK_DIR'), 'the gate must supply its built agent fixture'
    with tempfile.TemporaryDirectory(dir=ROOT.parent, prefix='.release-upgrade-') as scratch:
        folder = Path(scratch)
        old, old_consumer = build_published(folder)
        for mode in ('local', 'shared'):
            check_upgrade(mode, old, old_consumer, folder / f'{mode}-home')
            print(f'{mode}: published 0.2.0 home and consumer updated to 0.2.1')


if __name__ == '__main__':
    main()
