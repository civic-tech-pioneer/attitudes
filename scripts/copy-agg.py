#!/usr/bin/env python3
"""Copy the checked aggregate engine from an attitudes commit into a mod (TECHNICAL 1)."""
import argparse
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
SOURCE = 'attitudes-agg/src/lib.rs'
DESTINATION = pathlib.Path('logic/src/attitudes_agg/mod.rs')


def git(*args):
    return subprocess.check_output(['git', *args], cwd=ROOT, text=True,
                                   stderr=subprocess.DEVNULL).strip()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('commit', help='attitudes commit containing the aggregate source')
    parser.add_argument('consumer', type=pathlib.Path, help='existing consumer mod directory')
    parser.add_argument('--blob', help='pinned Git blob ID, retained after a squash merge')
    parser.add_argument('--check', action='store_true', help='compare the existing copy without writing')
    args = parser.parse_args()
    if not re.fullmatch(r'[0-9a-f]{7,64}', args.commit):
        parser.error('commit must be a Git object ID (7 to 64 lowercase hex characters)')
    if not (args.consumer / 'mod.toml').is_file() or not (args.consumer / 'logic/Cargo.toml').is_file():
        parser.error('consumer must be an existing Watane mod with mod.toml and logic/Cargo.toml')
    if args.blob and not re.fullmatch(r'[0-9a-f]{40,64}', args.blob):
        parser.error('--blob must be a full Git object ID')
    try:
        commit = git('rev-parse', '--verify', args.commit + '^{commit}')
        blob = git('rev-parse', commit + ':' + SOURCE)
        if args.blob and blob != args.blob:
            parser.error('--blob differs from the source at the given commit')
        source = git('show', commit + ':' + SOURCE) + '\n'
    except subprocess.CalledProcessError:
        if not (args.check and args.blob):
            parser.error('origin commit is unavailable; --check needs its pinned --blob')
        commit = args.commit
        try:
            source = git('cat-file', 'blob', args.blob) + '\n'
            if git('rev-parse', 'HEAD:' + SOURCE) != args.blob:
                parser.error('current aggregate source differs from the pinned blob')
        except subprocess.CalledProcessError:
            parser.error('pinned source blob is unavailable in this checkout')
        blob = args.blob
    first, rest = source.split('\n', 1)
    if not first.startswith('//!'):
        parser.error('aggregate source must start with a module doc line')
    copy = first + '\n// Copied verbatim from attitudes ' + commit + ':' + SOURCE + ' (blob ' + blob + ')\n' + rest
    destination = args.consumer / DESTINATION
    if args.check:
        if not destination.is_file() or destination.read_text() != copy:
            print(f'aggregate copy differs from {commit} ({blob}): {destination}', file=sys.stderr)
            return 1
        print(f'aggregate copy matches {commit} ({blob})')
        return 0
    destination.parent.mkdir(parents=True, exist_ok=True)
    destination.write_text(copy)
    print(f'copied aggregate source from {commit} ({blob}) to {destination}')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
