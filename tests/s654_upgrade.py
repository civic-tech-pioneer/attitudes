"""S654 release upgrade through a kept runner home (TECHNICAL 1; store TECHNICAL 7)."""
import json
import os
import subprocess
import tempfile
from pathlib import Path

from role_mock import copy_mod
from s648_served import AGENT, CONSUMER, ROOT, call, ok, start, stop


def old_attitudes(folder: Path) -> None:
    """Build the immediately previous package from unchanged source plus its old WIT version."""
    copy_mod(ROOT, folder)
    for name in ('wit/attitudes.wit', 'wit/world.wit'):
        path = folder / name
        contents = path.read_text()
        assert contents.count('mods:attitudes@0.2.1') == 1, name
        path.write_text(contents.replace('mods:attitudes@0.2.1', 'mods:attitudes@0.2.0'))
    (folder / '.watane-dev.json').write_text(json.dumps({'local_providers': {'agent': str(AGENT)}}))
    subprocess.run(['watane-dev', 'test', '--dir', str(folder)], check=True, timeout=180)


def check_upgrade(mode: str, old: Path, home: Path) -> None:
    space = f's654-upgrade-{mode}'
    first, ready = start(mode, [AGENT, old, CONSUMER], home)
    try:
        owner = next(mod for mod in ready['mods'] if mod['local'] == 'attitudes')
        probe = next(mod for mod in ready['mods'] if mod['local'] == 's648-probe')
        assert owner['change'] == 'new', owner
        assert call(ready, probe, 'probe.declare', {}) == 'ok'
        kinds = [f"{probe['identity']}#{kind}" for kind in ('subject.item', 'rating.score', 'rating.todo')]
        ok(ready, owner, 'owner.approve', {'space': space, 'identity': probe['identity'], 'reads': kinds, 'writes': kinds})
        written = call(ready, probe, 'probe.round-trip', {'space': space})
        assert '|a:' in written, written
        subject = written.split('|')[0]
        before = ok(ready, owner, 'api.current', {'space': space, 'kinds': [kinds[1]], 'subjects': [subject]})
        assert before, before
    finally:
        stop(first)

    second, ready = start(mode, [AGENT, ROOT, CONSUMER], home)
    try:
        owner2 = next(mod for mod in ready['mods'] if mod['local'] == 'attitudes')
        probe2 = next(mod for mod in ready['mods'] if mod['local'] == 's648-probe')
        assert owner2['identity'] == owner['identity'], (owner, owner2)
        assert owner2['change'] == 'update', owner2
        assert probe2['identity'] == probe['identity'], (probe, probe2)
        assert call(ready, probe2, 'probe.read-score', {'space': space, 'subject': subject}) == 'ok'
        after = ok(ready, owner2, 'api.current', {'space': space, 'kinds': [kinds[1]], 'subjects': [subject]})
        assert after == before, (before, after)
    finally:
        stop(second)


def main() -> None:
    assert os.environ.get('AGENT_MOCK_DIR'), 'the gate must supply its built agent fixture'
    with tempfile.TemporaryDirectory(dir=ROOT.parent, prefix='.s654-upgrade-') as scratch:
        folder = Path(scratch)
        old = folder / 'attitudes-old'
        old_attitudes(old)
        for mode in ('local', 'shared'):
            check_upgrade(mode, old, folder / f'{mode}-home')
            print(f'S654 {mode}: 0.2.0 home updated and retained its attitude')


if __name__ == '__main__':
    main()
