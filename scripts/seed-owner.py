#!/usr/bin/env python3
"""Fill the attitudes owner page on the real programs, for a person or a user-sim (design/TECHNICAL.md section 6).

Usage: python3 scripts/seed-owner.py          start a watane preview of the consumer fixture with the real
                                              attitudes mod, seed one space, print the owner page links
       python3 scripts/seed-owner.py --stop   stop that preview

The space `owner-demo` then holds the participant's own attitudes (each with Retract), on short and long
subject ids, and one recorded agent attitude of the fixture's judge role. Needs watane-dev and git on PATH
(the agent mock is cloned as in tests/role_mock.py).
"""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import urllib.request
from urllib.parse import quote, urlparse

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FIXTURE = os.path.join(ROOT, 'tests', 'fixtures', 'consumer')
IDENTITY = 'local/attitudes-consumer'
ITEM, COMPARE, SCORE, WORK = [IDENTITY + '#' + kind for kind in ('subject.item', 'subject.comparison', 'rating.score', 'rating.todo')]
SPACE = 'owner-demo'


def serve():
    # watane-dev refuses to scan a mod with ui-src/node_modules; keep it aside while the preview starts.
    modules = os.path.join(ROOT, 'ui-src', 'node_modules')
    stash = tempfile.mkdtemp(dir=os.path.dirname(ROOT), prefix='.attitudes-node-modules.')
    moved = os.path.isdir(modules)
    if moved:
        os.rename(modules, os.path.join(stash, 'node_modules'))
    # attitudes imports the agent provider: point it at the pinned mock, as check.sh does, for this start only.
    config = os.path.join(ROOT, '.watane-dev.json')
    old = open(config).read() if os.path.exists(config) else None
    try:
        if old is None:
            subprocess.run([sys.executable, os.path.join(ROOT, 'tests', 'role_mock.py'), '--prepare', tempfile.mkdtemp(prefix='attitudes-agent-mock.')],
                           cwd=ROOT, check=True, stdout=subprocess.DEVNULL)
        process = subprocess.run(['watane-dev', 'serve', '--json', '--dir', FIXTURE], cwd=ROOT, capture_output=True, text=True)
    finally:
        if old is None and os.path.exists(config):
            os.remove(config)
        if moved:
            os.rename(os.path.join(stash, 'node_modules'), modules)
        shutil.rmtree(stash, ignore_errors=True)
    response = json.loads(process.stdout.splitlines()[-1])
    if not response['ok']:
        raise RuntimeError(response)
    return response['result']


def owner_url(preview):
    return next(p['url'] for p in preview['pages'] if urlparse(p['url']).hostname.split('.')[0] == 'attitudes')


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
    origin = owner_url(preview).rstrip('/')
    request = urllib.request.Request('http://localhost:' + port + '/call', json.dumps({'fn': name, 'args': args}).encode(), headers={
        'Host': urlparse(origin).netloc, 'Origin': origin, 'Content-Type': 'application/json'})
    result = json.load(urllib.request.urlopen(request))
    assert 'ok' in result['value'], result
    return result['value']['ok']


def seed(preview):
    assert mcp(preview, 'declare') and mcp(preview, 'role-declare') is True
    kinds = [ITEM, COMPARE, SCORE, WORK]
    page(preview, 'owner.approve', {'space': SPACE, 'identity': IDENTITY, 'reads': kinds, 'writes': kinds})
    page(preview, 'owner.enable-role', {'space': SPACE, 'identity': IDENTITY, 'name': 'judge', 'enabled': True})
    # The judge's recorded verdict comes first: capability replay is refused once a live attitude exists.
    judged = mcp(preview, 'make-item', {'space': SPACE})
    assert mcp(preview, 'replay', {'space': SPACE, 'name': 'judge', 'item': judged}).startswith('a:')
    subjects = [page(preview, 'api.subject', {'space': SPACE, 'kind': ITEM, 'title': title, 'body': '', 'refs': []})
                for title in ('Bridge plan', 'Release 4.2', 'Library hours', 'Park bench', 'Night bus')]
    for n, subject in enumerate([judged, *subjects]):
        page(preview, 'api.state', {'space': SPACE, 'subject': subject, 'kind': SCORE, 'value': [n + 1, 16],
                                   'basis': 'opinion' if n % 2 else 'assessment', 'prov': {'source': 'seed'}, 'voice': 'self'})
    page(preview, 'api.state', {'space': SPACE, 'subject': subjects[0], 'kind': WORK, 'value': [1],
                               'basis': 'opinion', 'prov': {'source': 'seed'}, 'voice': 'self'})
    return subjects[0]


def main():
    if sys.argv[1:] == ['--stop']:
        subprocess.run(['watane-dev', 'serve', '--stop', '--dir', FIXTURE], cwd=ROOT, check=True)
        return
    preview = serve()
    linked = seed(preview)
    base = owner_url(preview)
    print(f'owner page:  {base}?space={SPACE}')
    print(f'linked card: {base}?space={SPACE}&subject={quote(linked, safe="")}&kind={quote(SCORE, safe="")}')
    print('stop with:   python3 scripts/seed-owner.py --stop')


if __name__ == '__main__':
    main()
