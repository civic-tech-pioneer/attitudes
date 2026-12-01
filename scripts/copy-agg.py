#!/usr/bin/env python3
"""Copy the checked aggregate engine from an attitudes commit into a mod (TECHNICAL 1)."""
import argparse
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
SOURCE = 'attitudes-agg/src/lib.rs'
DESTINATION = pathlib.Path('logic/src/attitudes_agg/mod.rs')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('commit', help='attitudes commit containing the aggregate source')
    parser.add_argument('consumer', type=pathlib.Path, help='consumer mod directory')
    parser.add_argument('--check', action='store_true', help='compare the existing copy without writing')
    args = parser.parse_args()
    commit = subprocess.check_output(['git', 'rev-parse', '--verify', args.commit + '^{commit}'],
                                     cwd=ROOT, text=True).strip()
    source = subprocess.check_output(['git', 'show', commit + ':' + SOURCE], cwd=ROOT, text=True)
    first, rest = source.split('\n', 1)
    if not first.startswith('//!'):
        raise ValueError('aggregate source must start with a module doc line')
    copy = first + '\n// Copied verbatim from attitudes ' + commit + ':' + SOURCE + '\n' + rest
    destination = args.consumer / DESTINATION
    if args.check:
        if not destination.is_file() or destination.read_text() != copy:
            print(f'aggregate copy differs from {commit}: {destination}', file=sys.stderr)
            return 1
        print(f'aggregate copy matches {commit}')
        return 0
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_text(copy)
    print(f'copied aggregate source from {commit} to {destination}')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
