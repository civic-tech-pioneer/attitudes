"""Check aggregates against current rows from the live C1 provider (TECHNICAL 4, 7)."""
import json
import os
import subprocess
import tempfile

from conformance import page, start, ROOT, SPACE

KIND = 'local/attitudes-consumer#rating.score'
ITEM = 'local/attitudes-consumer#subject.item'


def main():
    preview = None
    try:
        preview = start()
        subject = page(preview, 'api.subject', {
            'space': SPACE, 'kind': ITEM, 'title': 'Aggregate item', 'body': '', 'refs': []})
        record = page(preview, 'api.get', {'id': subject})
        assert record['kind'] == ITEM

        def snapshot():
            return {'subject_type': record['kind'], 'current': page(preview, 'api.current', {
                'space': SPACE, 'kinds': [KIND], 'subjects': [subject]})}

        before = snapshot()
        assert before['current'] == []
        page(preview, 'api.state', {'space': SPACE, 'subject': subject, 'kind': KIND,
                                    'value': [42], 'basis': 'opinion', 'prov': {'source': 'live aggregate'},
                                    'voice': 'self'})
        after = snapshot()
        assert len(after['current']) == 1 and after['current'][0]['subject'] == subject
        with tempfile.TemporaryDirectory() as temp:
            path = os.path.join(temp, 'current.json')
            with open(path, 'w', encoding='utf-8') as output:
                json.dump({'kind': KIND, 'before': before, 'after': after}, output)
            subprocess.run(['cargo', 'run', '--quiet', '--manifest-path',
                            os.path.join(ROOT, 'attitudes-agg', 'Cargo.toml'), '--example', 'live',
                            '--', path], cwd=ROOT, check=True)
    finally:
        if preview is not None:
            subprocess.run(['watane-dev', 'serve', '--stop', '--dir',
                            os.path.join(ROOT, 'tests', 'fixtures', 'consumer')],
                           cwd=ROOT, check=True, stdout=subprocess.DEVNULL)


if __name__ == '__main__':
    main()
