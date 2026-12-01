"""Run the copied aggregate source inside a live capability mod (TECHNICAL 4, 7)."""
import json
import os
import subprocess
import urllib.request

from conformance import page, ROOT

FIXTURE = os.path.join(ROOT, 'tests', 'fixtures', 'aggregate')
IDENTITY = 'local/aggregate-probe'
ITEM = IDENTITY + '#subject.item'
SCORE = IDENTITY + '#rating.score'
SPACE = 's240-aggregate-fixture'


def mcp(preview, name):
    request = urllib.request.Request(preview['mcp']['url'], json.dumps({
        'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call',
        'params': {'name': 'aggregate-probe_probe_' + name, 'arguments': {}}
    }).encode(), headers={'Authorization': 'Bearer ' + preview['mcp']['token'],
                         'Content-Type': 'application/json'})
    result = json.load(urllib.request.urlopen(request))
    assert 'error' not in result and not result['result'].get('isError'), result
    return json.loads(result['result']['content'][0]['text'])


def main():
    preview = None
    try:
        process = subprocess.run(['watane-dev', 'serve', '--json', '--dir', FIXTURE], cwd=ROOT,
                                 capture_output=True, text=True, check=True)
        preview = json.loads(process.stdout.splitlines()[-1])['result']
        assert mcp(preview, 'declare')
        page(preview, 'owner.approve', {'space': SPACE, 'identity': IDENTITY,
                                      'reads': [ITEM, SCORE], 'writes': [ITEM, SCORE]})
        assert json.loads(mcp(preview, 'run')) == {
            'before-rating': 0, 'before-worklist': 1,
            'after-rating': 1, 'after-worklist': 0, 'sources': 1
        }, 'copied crate did not change rating and worklist on real host'
        print('aggregate fixture: live current, rating and worklist passed')
    finally:
        if preview is not None:
            subprocess.run(['watane-dev', 'serve', '--stop', '--dir', FIXTURE], cwd=ROOT,
                           check=True, stdout=subprocess.DEVNULL)


if __name__ == '__main__':
    main()
