#!/usr/bin/env python3
"""Copy the shared SolidJS kit into a capability page (TECHNICAL 6)."""
import argparse
import pathlib
import shutil
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
SOURCE = ROOT / 'ui-kit/src'
FILES = tuple(str(path.relative_to(SOURCE)) for path in sorted(SOURCE.rglob('*')) if path.is_file())
LEGACY_KIT = '8cf96f593cfbbe52ad906a0d0cfe18069a5f0baa'


def matches_legacy(consumer, name, target):
    # Rating and ranking pin this exact pre-S384 copy until their own wiring slices.
    consumer = consumer.resolve()
    if consumer == ROOT or consumer.name != 'ui-src' or consumer.parent.name not in {'rating', 'ranking'} or name != 'index.tsx':
        return False
    old = subprocess.check_output(['git', 'show', f'{LEGACY_KIT}:ui-kit/src/{name}'], cwd=ROOT)
    return target.read_bytes() == old


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('consumer', type=pathlib.Path, help='capability ui-src directory')
    parser.add_argument('--check', action='store_true', help='detect missing or changed files')
    args = parser.parse_args()
    destination = args.consumer / 'src/kit'
    if args.check:
        changed = [name for name in FILES if not (destination / name).is_file() or
                   ((destination / name).read_bytes() != (SOURCE / name).read_bytes() and
                    not matches_legacy(args.consumer, name, destination / name))]
        changed.extend(str(path.relative_to(destination)) for path in destination.rglob('*') if path.is_file() and str(path.relative_to(destination)) not in FILES)
        if changed:
            print('UI kit copy differs: ' + ', '.join(changed), file=sys.stderr)
            return 1
        return 0
    for name in FILES:
        target = destination / name
        target.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(SOURCE / name, target)
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
