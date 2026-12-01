"""Run the consumer against the actual attitudes provider in a watane preview."""
import json
import os
import subprocess
import urllib.request
from urllib.parse import urlparse

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FIXTURE = os.path.join(ROOT, 'tests', 'fixtures', 'consumer')
IDENTITY = 'local/attitudes-consumer'
ITEM, COMPARE, SCORE, WORK = [IDENTITY + '#' + kind for kind in ('subject.item', 'subject.comparison', 'rating.score', 'rating.todo')]
SPACE = 's236-conformance'
LEAK = 's236-subject-leak'


def start():
    process = subprocess.run(['watane-dev', 'serve', '--json', '--dir', FIXTURE], cwd=ROOT, capture_output=True, text=True, check=True)
    response = json.loads(process.stdout.splitlines()[-1])
    if not response['ok']:
        raise RuntimeError(response)
    return response['result']


def mcp(preview, name, args=None):
    request = urllib.request.Request(preview['mcp']['url'], json.dumps({
        'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call',
        'params': {'name': 'attitudes-consumer_probe_' + name, 'arguments': args or {}}
    }).encode(), headers={'Authorization': 'Bearer ' + preview['mcp']['token'], 'Content-Type': 'application/json'})
    response = json.load(urllib.request.urlopen(request))
    assert 'error' not in response and not response['result'].get('isError'), response
    value = response['result']['content'][0]['text']
    try:
        return json.loads(value)
    except json.JSONDecodeError:
        return value


def page(preview, name, args):
    port = preview['mcp']['url'].split(':')[2].split('/')[0]
    origin = next(p['url'].rstrip('/') for p in preview['pages']
                  if urlparse(p['url']).hostname.split('.')[0] == 'attitudes')
    request = urllib.request.Request('http://localhost:' + port + '/call', json.dumps({'fn': name, 'args': args}).encode(), headers={
        'Host': 'attitudes.localhost:' + port, 'Origin': origin, 'Content-Type': 'application/json'})
    result = json.load(urllib.request.urlopen(request))
    assert 'ok' in result['value'], result
    return result['value']['ok']


def approve(preview, space, reads, writes):
    page(preview, 'owner.approve', {'space': space, 'identity': IDENTITY, 'reads': reads, 'writes': writes})


def main():
    preview = None
    try:
        preview = start()
        subject = page(preview, 'api.subject', {'space': SPACE, 'kind': ITEM, 'title': 'refusal target', 'body': '', 'refs': []})
        assert mcp(preview, 'refusal-codes', {'space': SPACE, 'subject': subject}) == ['not_declared'] * 9
        assert mcp(preview, 'denied', {'space': SPACE}), 'undeclared calls must be refused'
        assert mcp(preview, 'denial-code', {'space': SPACE}) == 'not_declared'
        assert mcp(preview, 'declare'), 'consumer declaration failed'
        assert mcp(preview, 'refusal-codes', {'space': SPACE, 'subject': subject}) == ['not_granted'] * 9
        assert mcp(preview, 'denied', {'space': SPACE}), 'declaration granted access'
        assert mcp(preview, 'denial-code', {'space': SPACE}) == 'not_granted'
        rows = page(preview, 'owner.access', {'space': SPACE})
        assert len(rows) == 1 and rows[0]['identity'] == IDENTITY and not rows[0]['approved-reads']
        approve(preview, SPACE, [ITEM, COMPARE, SCORE, WORK], [ITEM, COMPARE, SCORE, WORK])
        assert mcp(preview, 'voice-refusals', {'space': SPACE, 'subject': subject}) == ['invalid_voice'] * 4 + ['invalid_basis']
        before = mcp(preview, 'changed-count')
        assert mcp(preview, 'undeclared-kind', {'space': SPACE})
        assert mcp(preview, 'run'), 'real provider round trip failed'
        assert mcp(preview, 'changed-count') > before, 'changed event did not reach subscriber'
        other = 'another-space'
        other_subject = page(preview, 'api.subject', {'space': other, 'kind': ITEM, 'title': 'cross space', 'body': '', 'refs': []})
        assert mcp(preview, 'refusal-codes', {'space': other, 'subject': other_subject}) == ['not_granted'] * 9
        assert mcp(preview, 'denied', {'space': other}), 'cross-space calls were allowed'
        approve(preview, LEAK, [ITEM, SCORE], [ITEM, SCORE])
        assert mcp(preview, 'subject-leak', {'space': LEAK}), 'subject leak setup failed'
        approve(preview, LEAK, [SCORE], [ITEM, SCORE])
        assert mcp(preview, 'leak-blocked', {'space': LEAK}), 'adv_S236_subject_ref_leak'
        page(preview, 'owner.withdraw', {'space': SPACE, 'identity': IDENTITY})
        assert mcp(preview, 'refusal-codes', {'space': SPACE, 'subject': subject}) == ['not_granted'] * 9
        assert mcp(preview, 'denied', {'space': SPACE}), 'withdrawal did not apply to next call'
        page(preview, 'owner.remove', {'identity': IDENTITY})
        assert mcp(preview, 'refusal-codes', {'space': SPACE, 'subject': subject}) == ['not_declared'] * 9
        print('conformance: live attitudes provider, subject refs, access and leak checks passed')
    finally:
        if preview is not None:
            subprocess.run(['watane-dev', 'serve', '--stop', '--dir', FIXTURE], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)


if __name__ == '__main__':
    main()
