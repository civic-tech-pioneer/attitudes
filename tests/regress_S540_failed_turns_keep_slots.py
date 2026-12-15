"""S540 red: turns that end without an answer must not keep session slots (TECHNICAL 5, F-WRK-4)."""
import json
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from role_mock import (CASSETTE, IDENTITY, ITEM, SCORE, SPACE, WORK, command, mcp, page,
                       setup_preview)


def prepared(tmp):
    preview = setup_preview(tmp)
    assert mcp(preview, 'role-declare') is True
    page(preview, 'attitudes', 'owner.approve', {'space': SPACE, 'identity': IDENTITY,
         'reads': [ITEM, WORK, SCORE], 'writes': [ITEM, WORK, SCORE]})
    item = mcp(preview, 'role-item', {'space': SPACE})
    created = page(preview, 'attitudes', 'api.get', {'id': item})
    subject = json.dumps({'type': created['kind'], 'title': created['title'],
                          'body': created['body'], 'refs': []}, sort_keys=True, separators=(',', ':'))
    answer = json.dumps([{'type': 'text', 'text': json.dumps(CASSETTE['answer'], separators=(',', ':'))}],
                        separators=(',', ':'))
    page(preview, 'agent', 'script.install', {'profile': CASSETTE['profile'], 'subject': subject,
         'answer': answer, 'failed': False})
    page(preview, 'agent', 'script.allow', {'client': 'local/attitudes', 'profile': CASSETTE['profile']})
    page(preview, 'attitudes', 'owner.enable-role', {'space': SPACE, 'identity': IDENTITY,
         'name': 'rater', 'enabled': True})
    return preview, subject, answer


def turn(preview):
    item = mcp(preview, 'role-item', {'space': SPACE})
    return mcp(preview, 'role-turn-detailed', {'space': SPACE, 'item': item})


def main():
    profile = CASSETTE['profile']
    # 1. C5 answers `failed` (no session id reaches attitudes) 64 times.
    with tempfile.TemporaryDirectory(prefix='s540-red-') as directory:
        tmp = Path(directory)
        preview = None
        try:
            preview, subject, answer = prepared(tmp)
            page(preview, 'agent', 'script.install', {'profile': profile, 'subject': subject,
                 'answer': answer, 'failed': True})
            assert {turn(preview) for _ in range(64)} == {'error:failed'}
            page(preview, 'agent', 'script.install', {'profile': profile, 'subject': subject,
                 'answer': answer, 'failed': False})
            after_failed = turn(preview)
        finally:
            if preview is not None:
                command('watane-dev', 'serve', '--stop', '--dir', str(tmp / 'aggregate'))
    # 2. 64 held turns are dropped (role-cap-held returns), nothing is in flight.
    with tempfile.TemporaryDirectory(prefix='s540-red-') as directory:
        tmp = Path(directory)
        preview = None
        try:
            preview, subject, answer = prepared(tmp)
            page(preview, 'agent', 'script.hold', {'profile': profile, 'subject': subject})
            try:
                assert mcp(preview, 'role-cap-held', {'space': SPACE}) == 'session-limit'
            finally:
                page(preview, 'agent', 'script.release', {'profile': profile, 'subject': subject})
            after_dropped = turn(preview)
        finally:
            if preview is not None:
                command('watane-dev', 'serve', '--stop', '--dir', str(tmp / 'aggregate'))
    # TECHNICAL 5: "Only turns in flight keep session slots."
    assert not after_failed.startswith('error:'), f'after 64 C5-failed turns: {after_failed}'
    assert not after_dropped.startswith('error:'), f'after 64 dropped turns: {after_dropped}'
    print('regress S540: failed and dropped turns free their slots')


if __name__ == '__main__':
    main()
