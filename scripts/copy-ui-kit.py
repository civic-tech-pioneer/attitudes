#!/usr/bin/env python3
"""Copy the shared SolidJS kit into a capability page (TECHNICAL 6)."""
import argparse
import pathlib
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
SOURCE = ROOT / 'ui-kit/src'
FILES = ('index.tsx', 'tokens.css')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('consumer', type=pathlib.Path, help='capability ui-src directory')
    parser.add_argument('--check', action='store_true', help='detect missing or changed files')
    args = parser.parse_args()
    destination = args.consumer / 'src/kit'
    if args.check:
        changed = [name for name in FILES if not (destination / name).is_file() or (destination / name).read_bytes() != (SOURCE / name).read_bytes()]
        if changed:
            print('UI kit copy differs: ' + ', '.join(changed), file=sys.stderr)
            return 1
        return 0
    destination.mkdir(parents=True, exist_ok=True)
    for name in FILES:
        shutil.copyfile(SOURCE / name, destination / name)
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
