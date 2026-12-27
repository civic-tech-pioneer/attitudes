"""Concurrent served role turns and person writes (store TECHNICAL 5)."""
import json
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from role_mock import CASSETTE, IDENTITY, ITEM, ROOT, SCORE, SPACE, WORK, command, mcp, page, setup_preview


def wait_claims(preview, items):
    for _ in range(100):
        claims = page(preview, 'attitudes', 'api.claims', {'space': SPACE})
        if items <= {claim['item'] for claim in claims}:
            return
        time.sleep(0.05)
    raise AssertionError(('claims not published', items, claims))


def main():
    with tempfile.TemporaryDirectory(prefix='s639-role-', dir=ROOT.parent) as directory:
        tmp = Path(directory)
        preview = None
        try:
            preview = setup_preview(tmp)
            assert mcp(preview, 'role-declare') is True
            assert mcp(preview, 'role-declare-second') is True
            page(preview, 'attitudes', 'owner.approve', {'space': SPACE, 'identity': IDENTITY,
                'reads': [ITEM, WORK, SCORE], 'writes': [ITEM, WORK, SCORE]})
            page(preview, 'attitudes', 'owner.enable-role', {'space': SPACE,
                'identity': IDENTITY, 'name': 'rater', 'enabled': True})
            page(preview, 'attitudes', 'owner.enable-role', {'space': SPACE,
                'identity': IDENTITY, 'name': 'rater-second', 'enabled': True})
            answer = json.dumps([{'type': 'text', 'text': json.dumps(CASSETTE['answer'])}])
            subject = json.dumps({'type': CASSETTE['subject']['kind'], 'title': 'Fixture role item',
                'body': 'Rate this fixture.', 'refs': []}, sort_keys=True, separators=(',', ':'))
            page(preview, 'agent', 'script.install', {'profile': CASSETTE['profile'],
                'subject': subject, 'answer': answer, 'failed': False})
            page(preview, 'agent', 'script.allow', {'client': 'local/attitudes', 'profile': CASSETTE['profile']})
            page(preview, 'agent', 'script.install', {'profile': 'fixture-rater-second',
                'subject': subject, 'answer': answer, 'failed': False})
            page(preview, 'agent', 'script.allow', {'client': 'local/attitudes', 'profile': 'fixture-rater-second'})
            page(preview, 'agent', 'script.hold', {'profile': CASSETTE['profile'], 'subject': subject})
            page(preview, 'agent', 'script.hold', {'profile': 'fixture-rater-second', 'subject': subject})
            first, second = [mcp(preview, 'role-item', {'space': SPACE}) for _ in range(2)]
            with ThreadPoolExecutor(max_workers=2) as pool:
                first_turn = pool.submit(mcp, preview, 'role-turn-detailed', {'space': SPACE, 'item': first})
                try:
                    wait_claims(preview, {first})
                    second_turn = pool.submit(mcp, preview, 'role-turn-second', {'space': SPACE, 'item': second})
                    wait_claims(preview, {first, second})
                    # The mock keeps all scripts under one state key. Start and
                    # release its calls in order to isolate C1's behavior.
                    page(preview, 'agent', 'script.release', {'profile': CASSETTE['profile'], 'subject': subject})
                    first_id = first_turn.result(timeout=30)
                finally:
                    page(preview, 'agent', 'script.release', {'profile': 'fixture-rater-second', 'subject': subject})
                    page(preview, 'agent', 'script.release', {'profile': CASSETTE['profile'], 'subject': subject})
                ids = [first_id, second_turn.result(timeout=30)]
            rows = page(preview, 'attitudes', 'api.current', {'space': SPACE,
                'kinds': [SCORE], 'subjects': [first, second]})
            assert len(ids) == len(set(ids)) == 2 and {row['id'] for row in rows} == set(ids), (ids, rows)
            history = page(preview, 'attitudes', 'api.history', {'space': SPACE,
                'kinds': [SCORE], 'subjects': [first, second]})
            assert sorted(entry['attitude']['id'] for entry in history) == sorted(ids), history  # F-AGT-1 / F-ATT-1 / F-WRK-4: one saved answer per role.
            print('S639 overlapping role turns:', ids, 'stored:', [row['id'] for row in rows])

            page(preview, 'agent', 'script.hold', {'profile': CASSETTE['profile'], 'subject': subject})
            third = mcp(preview, 'role-item', {'space': SPACE})
            with ThreadPoolExecutor(max_workers=1) as pool:
                turn = pool.submit(mcp, preview, 'role-turn-detailed', {'space': SPACE, 'item': third})
                wait_claims(preview, {third})
                person_id = page(preview, 'attitudes', 'api.state', {'space': SPACE, 'subject': third,
                    'kind': SCORE, 'value': [9], 'basis': 'opinion',
                    'prov': {'source': 's639-person'}, 'voice': 'self'})
                page(preview, 'agent', 'script.release', {'profile': CASSETTE['profile'], 'subject': subject})
                role_id = turn.result(timeout=30)
            rows = page(preview, 'attitudes', 'api.current', {'space': SPACE,
                'kinds': [SCORE], 'subjects': [third]})
            assert {row['id'] for row in rows} == {person_id, role_id}, (person_id, role_id, rows)
            history = page(preview, 'attitudes', 'api.history', {'space': SPACE,
                'kinds': [SCORE], 'subjects': [third]})
            assert sorted(entry['attitude']['id'] for entry in history) == sorted([person_id, role_id]), history  # F-ATT-1 / F-WRK-4: both writes remain in the log.
            print('S639 person and role:', person_id, role_id, 'stored:', [row['id'] for row in rows])
        finally:
            if preview is not None:
                command('watane-dev', 'serve', '--stop', '--dir', str(tmp / 'aggregate'))


if __name__ == '__main__':
    main()
