"""Upgrade a home from the published source (TECHNICAL 1; store TECHNICAL 7)."""
import hashlib
import json
import os
import subprocess
import tempfile
from pathlib import Path

from role_mock import copy_mod
from s648_served import AGENT, CONSUMER, ROOT, call, ok, start, stop

PUBLISHED = {'0.2.0': ('16a2c0de5734a6125f17f0d3cbc0ae8819293ba7', '3023618981d3aff2645a73a5b58c6f44e6187f6eed4b7c09f7298a0bff5e9a77', '3023618981d3aff2645a73a5b58c6f44e6187f6eed4b7c09f7298a0bff5e9a77'),
             '0.2.1': ('ccbbdcf8a6f477039ddf9254bc3983af56562809', 'cb2962c6b72009a2e016b5091f63320cbe8435ba1dd3c5d3a5e2fda21571896c', '44cd5fb6a9ae2c448e070ccffcb6923fd08c7373530cafe656d0f6f5686e17a0')}
CURRENT_PROBE = ROOT / 'tests/fixtures/release-upgrade/consumer'


def command(*args: str, cwd: Path | None = None) -> str:
    result = subprocess.run(args, cwd=cwd, text=True, capture_output=True, timeout=180, check=True)
    return result.stdout.strip()


def build_published(folder: Path, version: str) -> tuple[Path, Path, Path]:
    folder.mkdir()
    source = folder / 'source'
    source.mkdir()
    commit, digest, consumer_digest = PUBLISHED[version]
    assert command('git', 'rev-parse', commit, cwd=ROOT) == commit
    archive = subprocess.Popen(['git', '-C', str(ROOT), 'archive', commit], stdout=subprocess.PIPE)
    assert archive.stdout is not None
    try:
        extracted = subprocess.run(['tar', '-x', '-C', str(source)], stdin=archive.stdout, timeout=180)
    finally:
        archive.stdout.close()
    assert archive.wait(timeout=180) == 0 and extracted.returncode == 0
    old = folder / 'published-attitudes'
    copy_mod(source, old)
    old_wit = (old / 'wit/attitudes.wit').read_bytes()
    consumer = old / 'tests/fixtures/consumer'
    assert old_wit.startswith(f'package mods:attitudes@{version};\n'.encode())
    assert hashlib.sha256(old_wit).hexdigest() == digest
    # F0.2: this consumer carries the actual published interface, not a later copy.
    consumer_wit = (consumer / 'wit/deps/attitudes/attitudes.wit').read_bytes()
    assert consumer_wit.startswith(f'package mods:attitudes@{version};\n'.encode())
    assert hashlib.sha256(consumer_wit).hexdigest() == consumer_digest
    if version == '0.2.0': assert consumer_wit == old_wit
    (old / '.watane-dev.json').write_text(json.dumps({'local_providers': {'agent': str(AGENT)}}))
    command('watane-dev', 'test', '--dir', str(old))
    command('watane-dev', 'test', '--dir', str(consumer))
    old_probe = folder / 'old-probe'
    copy_mod(CONSUMER, old_probe)
    (old_probe / 'wit/deps/attitudes/attitudes.wit').write_bytes(old_wit)
    for relative in ('wit/world.wit', 'wit/deps/attitudes/world.wit'):
        path = old_probe / relative
        path.write_text(path.read_text().replace('mods:attitudes/api@0.2.2', f'mods:attitudes/api@{version}')
                        .replace('package mods:attitudes@0.2.2;', f'package mods:attitudes@{version};'))
    command('watane-dev', 'test', '--dir', str(old_probe))
    return old, consumer, old_probe


def mod(ready: dict, slug: str) -> dict:
    return next(row for row in ready['mods'] if row['local'] == slug)


def saved(ready: dict, owner: dict, space: str, subject: str, score: str, shared: str | None) -> dict:
    return {
        'access': ok(ready, owner, 'owner.access', {'space': space}),
        'subject': ok(ready, owner, 'api.get', {'id': subject}),
        'current': ok(ready, owner, 'api.current', {'space': space, 'kinds': [score], 'subjects': [subject]}),
        'history': ok(ready, owner, 'api.history', {'space': space, 'kinds': [score], 'subjects': [subject]}),
        'drafts': ok(ready, owner, 'api.drafts', {'space': space}),
        'roles': ok(ready, owner, 'api.roles', {'space': space}),
        'spaces': ok(ready, owner, 'sharing.spaces', {}),
        'shared': ok(ready, owner, 'sharing.members', {'space': shared}) if shared else None,
    }


def page_allows_self(ready: dict, owner: dict, identity: str, space: str, subject: str) -> None:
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
            row = page.locator(f'section[aria-labelledby="access-title"] article[data-identity="{identity}"]')
            row.get_by_text('may draft for you, but not state as you.', exact=False).wait_for()
            key = row.locator('.mod-label code').inner_text()
            row.get_by_role('button', name='Let this mod state as you').click()
            page.get_by_role('status').filter(has_text='Allowed ').filter(has_text=key).filter(has_text=f' in {space}.').wait_for()
            row.get_by_role('button', name='Withdraw access').click()
            page.get_by_role('status').filter(has_text='Withdrew access for ').filter(has_text=key).filter(has_text=f' in {space}.').wait_for()
            assert identity not in ok(ready, owner, 'owner.self-state-access', {'space': space})
            probe = mod(ready, 's648-probe')
            assert call(ready, probe, 'probe.self-state', {'space': space, 'subject': subject}) == 'error:not_granted'
            row.get_by_role('button', name='Approve all of this').click()
            page.get_by_role('status').filter(has_text='Approved all requested access for ').filter(has_text=key).filter(has_text=f' in {space}.').wait_for()
            assert identity in ok(ready, owner, 'owner.self-state-access', {'space': space})
        finally:
            browser.close()


def page_has_undated_draft(owner: dict, space: str) -> None:
    from playwright.sync_api import sync_playwright
    with sync_playwright() as playwright:
        system_chromium = Path('/usr/bin/chromium')
        browser = playwright.chromium.launch(
            executable_path=str(system_chromium) if system_chromium.is_file() else None,
            args=['--no-sandbox', '--host-resolver-rules=MAP *.localhost 127.0.0.1'])
        try:
            page = browser.new_page()
            page.goto(owner['url'])
            page.locator('#space').fill(space)
            page.get_by_role('button', name='Load space').click()
            page.locator('#draft-list').get_by_text('Date not recorded: drafted before this version.', exact=False).wait_for()
        finally:
            browser.close()


def check_upgrade(mode: str, version: str, old: Path, old_consumer: Path, old_s648: Path, home: Path) -> None:
    space = f's665-published-{version}-{mode}'
    first, ready = start(mode, [AGENT, old, old_consumer, old_s648], home)
    try:
        owner = mod(ready, 'attitudes')
        old_probe = mod(ready, 'attitudes-consumer')
        probe = mod(ready, 's648-probe')
        assert owner['change'] == 'new', owner
        assert call(ready, old_probe, 'probe.ping', {}) is True
        assert call(ready, old_probe, 'probe.c10-spaces', {}) == []
        if mode == 'local':
            assert call(ready, old_probe, 'probe.declare', {}) is True
            old_kinds = ['local/attitudes-consumer#' + kind for kind in
                         ('subject.item', 'subject.comparison', 'rating.score', 'rating.todo')]
            ok(ready, owner, 'owner.approve', {'space': 's236-conformance', 'identity': old_probe['identity'],
                                              'reads': old_kinds, 'writes': old_kinds})
            assert call(ready, old_probe, 'probe.run', {}) is True
            old_before = call(ready, old_probe, 'probe.history-check', {'space': 's236-conformance'})
            assert old_before and not any(row.startswith('error:') for row in old_before), old_before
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
        read_only_space = f'{space}-read-only'
        ok(ready, owner, 'owner.approve', {'space': read_only_space, 'identity': identity, 'reads': kinds, 'writes': []})
        before = saved(ready, owner, space, subject, kinds[1], shared)
        consent_before = ok(ready, owner, 'owner.self-state-access', {'space': space}) if version == '0.2.1' else []
        if version == '0.2.1':
            assert identity in consent_before, consent_before
            assert identity not in ok(ready, owner, 'owner.self-state-access', {'space': read_only_space})
        assert before['subject']['id'] == subject, before['subject']
        assert len(before['history']) >= 2, before['history']
        assert any(row['identity'] == identity and row['approved-writes'] == sorted(kinds)
                   for row in before['access']), before['access']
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
        if mode == 'shared':
            assert not owner2['identity'].startswith('local/'), owner2
        assert old_probe2['identity'] == old_probe['identity'], (old_probe, old_probe2)
        assert probe2['identity'] == identity, (probe, probe2)
        assert call(ready, old_probe2, 'probe.ping', {}) is True
        assert call(ready, old_probe2, 'probe.c10-spaces', {}) == []
        if mode == 'local':
            assert call(ready, old_probe2, 'probe.history-check', {'space': 's236-conformance'}) == old_before
        assert saved(ready, owner2, space, subject, kinds[1], shared) == before
        if version == '0.2.1': assert ok(ready, owner2, 'owner.self-state-access', {'space': space}) == consent_before
        assert identity not in ok(ready, owner2, 'owner.self-state-access', {'space': read_only_space})
        assert any(row['identity'] == identity and row['approved-reads'] == sorted(kinds) and row['approved-writes'] == []
                   for row in ok(ready, owner2, 'owner.access', {'space': read_only_space}))
        dates = ok(ready, owner2, 'owner.draft-dates', {'space': space})
        assert any(row['id'] == pending and row['drafted-at'] is None and row['replaces-self'] is True for row in dates), dates
        page_has_undated_draft(owner2, space)
        if version == '0.2.0':
            # F-AGT-6: an approval written by 0.2.0 gives no consent to the new self path.
            assert identity not in ok(ready, owner2, 'owner.self-state-access', {'space': space})
            assert call(ready, probe2, 'probe.self-state', {'space': space, 'subject': subject}) == 'error:self_state_not_granted'
            page_allows_self(ready, owner2, identity, space, subject)
        assert identity in ok(ready, owner2, 'owner.self-state-access', {'space': space})
        stated = call(ready, probe2, 'probe.self-state', {'space': space, 'subject': subject})
        assert stated.startswith('a:'), stated
        current = ok(ready, owner2, 'api.current', {'space': space, 'kinds': [kinds[1]], 'subjects': [subject]})
        assert any(row['id'] == stated and row['voice'] == 'self' for row in current), current
    finally:
        stop(second)


def main() -> None:
    # The current old-consumer probe is pinned to the published 0.2.1 WIT.
    assert hashlib.sha256((CURRENT_PROBE / 'wit/deps/attitudes/attitudes.wit').read_bytes()).hexdigest() == PUBLISHED['0.2.1'][1]
    assert os.environ.get('AGENT_MOCK_DIR'), 'the gate must supply its built agent fixture'
    with tempfile.TemporaryDirectory(dir=ROOT.parent, prefix='.release-upgrade-') as scratch:
        folder = Path(scratch)
        for version in ('0.2.0', '0.2.1'):
            old, old_consumer, old_s648 = build_published(folder / version, version)
            for mode in ('local', 'shared'):
                check_upgrade(mode, version, old, old_consumer, old_s648, folder / f'{version}-{mode}-home')
                print(f'{mode}: published {version} home and consumer updated to 0.2.2')


if __name__ == '__main__':
    main()
