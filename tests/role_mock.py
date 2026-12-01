"""Exercise the fixture role with a scripted sessions provider (TECHNICAL 5, 6)."""
import json
import sys
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import urllib.request
from urllib.parse import urlparse

ROOT = Path(__file__).resolve().parents[1]
ROLE = ROOT / 'tests/fixtures/aggregate'
CASSETTE = json.loads((ROLE / 'cassette.json').read_text())
SPACE = CASSETTE['space']
IDENTITY = 'local/aggregate-probe'
ITEM = IDENTITY + '#subject.item'
WORK = IDENTITY + '#rating.todo'
SCORE = IDENTITY + '#rating.score'
MOCK_PR = 'https://github.com/civic-tech-pioneer/agentic-harness.git'


def command(*args, cwd=None):
    p = subprocess.run(args, cwd=cwd, text=True, capture_output=True)
    if p.returncode:
        raise RuntimeError(f'{args}:\n{p.stdout}\n{p.stderr}')
    return p.stdout


def mock_source(dest):
    source = os.environ.get('S243_MOCK_DIR')
    if source:
        return Path(source).resolve()
    checkout = dest / 'agentic-harness'
    command('git', 'clone', '--quiet', '--filter=blob:none', MOCK_PR, str(checkout))
    # The source branch remains available before merge; main contains the mod after merge.
    if not (checkout / 'mock/mod.toml').exists():
        command('git', 'fetch', '--quiet', 'origin', 'slice/S239', cwd=checkout)
        command('git', 'checkout', '--quiet', 'FETCH_HEAD', cwd=checkout)
    return checkout / 'mock'


def copy_mod(source, dest):
    shutil.copytree(source, dest, ignore=shutil.ignore_patterns('.git', 'target', 'node_modules', '.watane-dev.json', 'logic.wasm'))


def setup_preview(tmp):
    mock = mock_source(tmp)
    copy_mod(ROOT, tmp / 'attitudes')
    copy_mod(ROLE, tmp / 'aggregate')
    # Local provider paths are regenerated inside the disposable checkout.
    (tmp / 'attitudes/.watane-dev.json').write_text(json.dumps({'local_providers': {'agent': str(mock)}}))
    (tmp / 'aggregate/.watane-dev.json').write_text(json.dumps({'local_providers': {'attitudes': str(tmp / 'attitudes')}}))
    response = json.loads(command('watane-dev', 'serve', '--json', '--dir', str(tmp / 'aggregate')).splitlines()[-1])
    if not response['ok']:
        raise RuntimeError(response)
    return response['result']


def page(preview, package, name, args, expect_error=False):
    port = preview['mcp']['url'].split(':')[2].split('/')[0]
    url = next(p['url'] for p in preview['pages'] if urlparse(p['url']).hostname.split('.')[0] == package)
    request = urllib.request.Request('http://localhost:' + port + '/call',
        json.dumps({'fn': name, 'args': args}).encode(),
        headers={'Host': urlparse(url).netloc, 'Origin': url.rstrip('/'),
                 'Content-Type': 'application/json'})
    response = json.load(urllib.request.urlopen(request))
    key = 'err' if expect_error else 'ok'
    assert key in response['value'], response
    return response['value'][key]


def mcp(preview, name, args=None):
    request = urllib.request.Request(preview['mcp']['url'], json.dumps({
        'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call',
        'params': {'name': 'aggregate-probe_probe_' + name, 'arguments': args or {}}
    }).encode(), headers={'Authorization': 'Bearer ' + preview['mcp']['token'],
                         'Content-Type': 'application/json'})
    response = json.load(urllib.request.urlopen(request))
    assert 'error' not in response and not response['result'].get('isError'), response
    value = response['result']['content'][0]['text']
    try:
        return json.loads(value)
    except json.JSONDecodeError:
        return value


def main():
    with tempfile.TemporaryDirectory(prefix='s243-role-') as directory:
        tmp = Path(directory)
        preview = None
        try:
            preview = setup_preview(tmp)
            assert mcp(preview, 'role-declare') is True
            page(preview, 'attitudes', 'owner.approve', {'space': SPACE, 'identity': IDENTITY,
                 'reads': [ITEM, WORK, SCORE], 'writes': [ITEM, SCORE]})
            item = mcp(preview, 'role-item', {'space': SPACE})
            assert item.startswith(ITEM + ':'), item
            assert page(preview, 'attitudes', 'owner.replay', {'space': SPACE,
                'identity': IDENTITY, 'name': 'rater', 'item': item, 'value': CASSETTE['answer']},
                expect_error=True) == 'not_demo_space'
            page(preview, 'attitudes', 'owner.demo-space', {'space': SPACE, 'enabled': True})
            recorded = page(preview, 'attitudes', 'owner.replay', {'space': SPACE,
                'identity': IDENTITY, 'name': CASSETTE['role'], 'item': item, 'value': CASSETTE['answer']})
            assert recorded
            rows = mcp(preview, 'role-current', {'space': SPACE, 'item': item})
            assert rows == [{'value': CASSETTE['answer'], 'source': 'recorded',
                'voice': f'agent:{IDENTITY}/rater/fixture-rater', 'state': 'stated',
                'basis': 'assessment'}], rows  # ac1: seeded cassette has recorded provenance
            assert page(preview, 'attitudes', 'api.claims', {'space': SPACE}) == []
            assert page(preview, 'agent', 'sessions.list', {'after': None, 'max': 10}) == []
            page(preview, 'attitudes', 'owner.enable-role', {'space': SPACE,
                'identity': IDENTITY, 'name': 'rater', 'enabled': True})
            subject = json.dumps([{'type': 'text', 'text': item}], sort_keys=True, separators=(',', ':'))
            answer = json.dumps(CASSETTE['mock_answer'], separators=(',', ':'))
            page(preview, 'agent', 'script.install', {'profile': 'fixture-rater',
                 'subject': subject, 'answer': answer, 'failed': False})
            session = mcp(preview, 'role-run', {'space': SPACE, 'item': item})
            assert session and not session.startswith('error:'), session
            claims = page(preview, 'attitudes', 'api.claims', {'space': SPACE})
            assert len(claims) == 1 and claims[0]['item'] == item
            completed = mcp(preview, 'role-complete', {'space': SPACE, 'item': item})
            assert completed and not completed.startswith('error:'), completed
            rows = mcp(preview, 'role-current', {'space': SPACE, 'item': item})
            assert rows == [{'value': [42], 'source': f'session:{session}',
                'voice': f'agent:{IDENTITY}/rater/fixture-rater', 'state': 'stated',
                'basis': 'assessment'}], rows  # ac2: C5 session answer became an attitude
            assert page(preview, 'attitudes', 'api.claims', {'space': SPACE}) == []
            print('role mock: recorded cassette and C5 session completion passed')
        finally:
            if preview is not None:
                command('watane-dev', 'serve', '--stop', '--dir', str(tmp / 'aggregate'))


if __name__ == '__main__':
    if len(sys.argv) == 3 and sys.argv[1] == '--prepare':
        mock = mock_source(Path(sys.argv[2]))
        (ROOT / '.watane-dev.json').write_text(json.dumps({'local_providers': {'agent': str(mock)}}))
        print(mock)
    else:
        main()
