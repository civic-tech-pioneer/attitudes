"""Run the consumer against the actual attitudes provider in a watane preview."""
import json
import os
import re
import subprocess
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from urllib.parse import urlparse

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
assert not re.search(r'(?m)^\s*[\w-]+:\s*func\(',
    open(os.path.join(ROOT, 'wit', 'attitudes.wit'), encoding='utf-8').read()), 'C1 function must be async'
FIXTURE = os.path.join(ROOT, 'tests', 'fixtures', 'consumer')
IDENTITY = 'local/attitudes-consumer'
ITEM, COMPARE, SCORE, WORK = [IDENTITY + '#' + kind for kind in ('subject.item', 'subject.comparison', 'rating.score', 'rating.todo')]
SPACE = 's236-conformance'
LEAK = 's236-subject-leak'


def start():
    if os.path.exists(os.path.join(ROOT, 'ui-src', 'node_modules')):
        raise RuntimeError('The gate moves ui-src/node_modules aside while watane-dev scans the mod; run conformance.py after that step')
    process = subprocess.run(['watane-dev', 'serve', '--json', '--dir', FIXTURE], cwd=ROOT, capture_output=True, text=True)
    if process.returncode:
        raise RuntimeError(f'watane-dev serve failed: {process.stdout}\n{process.stderr}')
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


def page_result(preview, name, args):
    port = preview['mcp']['url'].split(':')[2].split('/')[0]
    origin = next(p['url'].rstrip('/') for p in preview['pages']
                  if urlparse(p['url']).hostname.split('.')[0] == 'attitudes')
    request = urllib.request.Request('http://localhost:' + port + '/call', json.dumps({'fn': name, 'args': args}).encode(), headers={
        'Host': 'attitudes.localhost:' + port, 'Origin': origin, 'Content-Type': 'application/json'})
    result = json.load(urllib.request.urlopen(request))
    return result['value']


def page(preview, name, args):
    result = page_result(preview, name, args)
    assert 'ok' in result, result
    return result['ok']


def s626_refused(preview, subject, code):
    # F-SAF-1: the additive direct calls keep C1's declaration and grant refusals.
    for voice in ('agent', 'self'):
        args = {'space': SPACE, 'subject': subject, 'voice': voice, 'named-mod': None}
        assert mcp(preview, 's626-state-as', {**args, 'value': [1]}) == f'error:{code}'
        assert mcp(preview, 's626-retract-as', args) == f'error:{code}'


def approve(preview, space, reads, writes):
    page(preview, 'owner.approve', {'space': space, 'identity': IDENTITY, 'reads': reads, 'writes': writes})


def main():
    preview = None
    try:
        preview = start()
        # F-SUB-1: the provider creates a typed, titled subject in the chosen space.
        subject = page(preview, 'api.subject', {'space': SPACE, 'kind': ITEM, 'title': 'refusal target', 'body': '', 'refs': []})
        created = page(preview, 'api.get', {'id': subject})
        assert created['kind'] == ITEM and created['title'] == 'refusal target'
        assert mcp(preview, 'refusal-codes', {'space': SPACE, 'subject': subject}) == ['not_declared'] * 10
        s626_refused(preview, subject, 'not_declared')
        assert mcp(preview, 'denied', {'space': SPACE}), 'undeclared calls must be refused'
        assert mcp(preview, 'denial-code', {'space': SPACE}) == 'not_declared'
        assert mcp(preview, 'declare'), 'consumer declaration failed'
        assert mcp(preview, 'refusal-codes', {'space': SPACE, 'subject': subject}) == ['not_granted'] * 10
        s626_refused(preview, subject, 'not_granted')
        assert mcp(preview, 'denied', {'space': SPACE}), 'declaration granted access'
        assert mcp(preview, 'denial-code', {'space': SPACE}) == 'not_granted'
        rows = page(preview, 'owner.access', {'space': SPACE})
        assert len(rows) == 1 and rows[0]['identity'] == IDENTITY and not rows[0]['approved-reads']
        # C10 capability calls use the same per-kind approval boundary as C1 reads.
        assert mcp(preview, 'c10-spaces') == []
        assert mcp(preview, 'c10-pending', {'space': SPACE, 'kinds': [SCORE]}) == ['error:not_granted']
        assert mcp(preview, 'c10-current', {'space': SPACE, 'kinds': [SCORE]}) == ['error:not_granted']
        no_write_space = 's626-no-write'
        approve(preview, no_write_space, [], [])
        assert mcp(preview, 's626-state-as', {'space': no_write_space, 'subject': subject, 'voice': 'self', 'named-mod': None, 'value': [1]}) == 'error:not_granted'
        assert mcp(preview, 's626-retract-as', {'space': no_write_space, 'subject': subject, 'voice': 'self', 'named-mod': None}) == 'error:not_granted'
        assert page_result(preview, 'owner.allow-self-state', {'space': no_write_space, 'identity': IDENTITY}) == {'err': 'not_granted'}
        approve(preview, SPACE, [ITEM], [ITEM])
        assert mcp(preview, 'c10-current', {'space': SPACE, 'kinds': [ITEM]}) == []
        assert mcp(preview, 'c10-current', {'space': SPACE, 'kinds': [SCORE]}) == ['error:not_granted']
        assert mcp(preview, 'c10-pending', {'space': SPACE, 'kinds': [SCORE]}) == ['error:not_granted']
        assert mcp(preview, 'c10-share', {'space': SPACE, 'subject': subject, 'kind': SCORE, 'value': [1]}) == 'error:not_shared'
        before_approval = mcp(preview, 'c1-spaces')['marker']
        approve(preview, SPACE, [ITEM, COMPARE, SCORE, WORK], [ITEM, COMPARE, SCORE, WORK])
        after_approval = mcp(preview, 'c1-spaces', {'marker': before_approval})
        assert after_approval['error'] is None and after_approval['reread-all'], after_approval
        # C1-SP / F-SAF-1: the initial marker lists only readable spaces.
        initial = mcp(preview, 'c1-spaces')
        assert initial['reread-all'] and SPACE in initial['spaces'], initial
        marker = initial['marker']
        assert mcp(preview, 'c1-spaces', {'marker': 'unknown'})['reread-all']
        assert mcp(preview, 'c1-spaces', {'marker': marker})['spaces'] == []
        # F-ATT-5: the provider rejects an unknown basis; the consumer also checks stored bases.
        assert mcp(preview, 'voice-refusals', {'space': SPACE, 'subject': subject}) == ['invalid_voice'] * 4 + ['invalid_basis']
        before = mcp(preview, 'changed-count')
        assert mcp(preview, 'undeclared-kind', {'space': SPACE})
        # F-SUB-3, F-ATT-1, F-ATT-2, F-ATT-3: consumer checks refs, replacement,
        # retraction, and provenance including the supplied source.
        assert mcp(preview, 'run'), 'real provider round trip failed'
        assert mcp(preview, 'changed-count') > before, 'changed event did not reach subscriber'
        after = mcp(preview, 'c1-spaces', {'marker': marker})
        assert after['spaces'] == [SPACE] and not after['reread-all'], after
        # S273: history of the consumer's own kind, in log order, each entry marked.
        assert mcp(preview, 'history-check', {'space': SPACE}) == ['superseded', 'retracted', 'pending', 'retraction']
        assert mcp(preview, 'history-foreign', {'space': SPACE}) == 'kind_not_owned'
        # S273: a relayed judge verdict lands in the consumer's enabled judge role voice.
        assert mcp(preview, 'role-declare') is True
        demo_space = 's278-capability-demo'
        assert mcp(preview, 'replay', {'space': demo_space, 'name': 'judge', 'item': subject}) == 'error:role_disabled'
        before_demo_approval = mcp(preview, 'c1-spaces')['marker']
        approve(preview, demo_space, [ITEM, SCORE, WORK], [ITEM, SCORE, WORK])
        after_demo_approval = mcp(preview, 'c1-spaces', {'marker': before_demo_approval})
        assert after_demo_approval['error'] is None and after_demo_approval['reread-all'], after_demo_approval
        both_marker = mcp(preview, 'c1-spaces')['marker']
        assert mcp(preview, 'make-item', {'space': SPACE}).startswith(ITEM + ':')
        assert mcp(preview, 'make-item', {'space': demo_space}).startswith(ITEM + ':')
        both = mcp(preview, 'c1-spaces', {'marker': both_marker})
        assert both['spaces'] == sorted([SPACE, demo_space]) and not both['reread-all'], both
        own_item = mcp(preview, 'make-item', {'space': demo_space})
        assert own_item.startswith(ITEM + ':'), own_item
        assert mcp(preview, 'replay', {'space': demo_space, 'name': 'judge', 'item': own_item}) == 'error:role_disabled'
        page(preview, 'owner.enable-role', {'space': demo_space, 'identity': IDENTITY, 'name': 'judge', 'enabled': True})
        approve(preview, demo_space, [ITEM, SCORE, WORK], [ITEM, WORK])
        assert mcp(preview, 'replay', {'space': demo_space, 'name': 'judge', 'item': own_item}) == 'error:not_granted'
        approve(preview, demo_space, [ITEM, SCORE, WORK], [ITEM, SCORE, WORK])
        assert mcp(preview, 'replay', {'space': demo_space, 'name': 'other', 'item': own_item}) == 'error:role_missing'
        foreign_item = page(preview, 'api.subject', {'space': demo_space, 'kind': ITEM, 'title': 'page item', 'body': '', 'refs': []})
        assert mcp(preview, 'replay', {'space': demo_space, 'name': 'judge', 'item': foreign_item}) == 'error:item_not_owned'
        replayed = mcp(preview, 'replay', {'space': demo_space, 'name': 'judge', 'item': own_item})
        assert replayed.startswith('a:'), replayed
        assert page(preview, 'api.claims', {'space': demo_space}) == []
        replay_rows = page(preview, 'api.current', {'space': demo_space, 'kinds': [SCORE], 'subjects': [own_item]})
        assert len(replay_rows) == 1 and replay_rows[0]['id'] == replayed and replay_rows[0]['prov']['source'] == 'recorded'
        assert mcp(preview, 'replay', {'space': demo_space, 'name': 'judge', 'item': own_item}).startswith('a:')
        page(preview, 'api.state', {'space': demo_space, 'subject': own_item, 'kind': SCORE,
                                   'value': [1], 'basis': 'opinion', 'prov': {'source': 'live'}, 'voice': 'self'})
        assert mcp(preview, 'replay', {'space': demo_space, 'name': 'judge', 'item': own_item}) == 'error:live_attitudes_present'
        assert mcp(preview, 'relay', {'space': SPACE, 'item': subject, 'request': 'c8:req-1'}) == 'error:role_disabled'
        page(preview, 'owner.enable-role', {'space': SPACE, 'identity': IDENTITY, 'name': 'judge', 'enabled': True})
        compare = page(preview, 'api.subject', {'space': SPACE, 'kind': COMPARE, 'title': 'wrong kind', 'body': '', 'refs': []})
        assert mcp(preview, 'relay', {'space': SPACE, 'item': compare, 'request': 'c8:req-1'}) == 'error:subject_missing'
        assert mcp(preview, 'relay', {'space': SPACE, 'item': subject, 'request': ''}) == 'error:invalid_request'
        # F-SUB-2: the consumer states on the subject the page made, and the page reads that
        # attitude back on the same subject id.
        # F-AGT-5: this relay is an agent outside the space's roles using the interface, in its own
        # judge voice, only after the participant approved its kinds and enabled the role (above).
        relayed = mcp(preview, 'relay', {'space': SPACE, 'item': subject, 'request': 'c8:req-1'})
        assert relayed.startswith('a:'), relayed
        rows = page(preview, 'api.current', {'space': SPACE, 'kinds': [SCORE], 'subjects': [subject]})
        assert [(r['id'], r['voice'], r['basis'], r['state'], r['prov']['source'], r['prov']['capability']) for r in rows] == [
            (relayed, 'agent:' + IDENTITY + '/judge/jev', 'assessment', 'stated', 'relay:c8:req-1', IDENTITY)], rows
        # C1-JV: each judge gets a separate current voice under the capability's own role.
        first = mcp(preview, 'relay-labelled', {'space': SPACE, 'item': subject, 'request': 'c8:req-2', 'label': 'jev'})
        second = mcp(preview, 'relay-labelled', {'space': SPACE, 'item': subject, 'request': 'c8:req-3', 'label': 'outside'})
        assert first.startswith('a:') and second.startswith('a:'), (first, second)
        rows = page(preview, 'api.current', {'space': SPACE, 'kinds': [SCORE], 'subjects': [subject]})
        voices = {r['voice']: r['id'] for r in rows}
        assert voices['agent:' + IDENTITY + '/judge/jev'] == relayed
        assert voices['agent:' + IDENTITY + '/judge/jev/judge/jev'] == first
        assert voices['agent:' + IDENTITY + '/judge/jev/judge/outside'] == second
        assert mcp(preview, 'relay-labelled', {'space': SPACE, 'item': subject, 'request': 'c8:req-4', 'label': 'other/mod'}) == 'error:invalid_judge_label'
        third = mcp(preview, 'relay-labelled', {'space': SPACE, 'item': subject, 'request': 'c8:req-5', 'label': 'jev'})
        rows = page(preview, 'api.current', {'space': SPACE, 'kinds': [SCORE], 'subjects': [subject]})
        voices = {r['voice']: r['id'] for r in rows}
        assert len(rows) == 3, rows
        assert voices['agent:' + IDENTITY + '/judge/jev/judge/jev'] == third != first
        assert voices['agent:' + IDENTITY + '/judge/jev/judge/outside'] == second
        assert voices['agent:' + IDENTITY + '/judge/jev'] == relayed
        marker = mcp(preview, 'c1-spaces')['marker']
        other = 'another-space'
        other_subject = page(preview, 'api.subject', {'space': other, 'kind': ITEM, 'title': 'cross space', 'body': '', 'refs': []})
        hidden = mcp(preview, 'c1-spaces', {'marker': marker})
        assert hidden['marker'] == marker and hidden['spaces'] == [] and other not in hidden['marker'], hidden
        assert mcp(preview, 'refusal-codes', {'space': other, 'subject': other_subject}) == ['not_granted'] * 10
        assert mcp(preview, 'denied', {'space': other}), 'cross-space calls were allowed'
        approve(preview, LEAK, [ITEM, SCORE], [ITEM, SCORE])
        assert mcp(preview, 'subject-leak', {'space': LEAK}), 'subject leak setup failed'
        approve(preview, LEAK, [SCORE], [ITEM, SCORE])
        assert mcp(preview, 'leak-blocked', {'space': LEAK}), 'adv_S236_subject_ref_leak'
        # F-AGT-6 / F-ATT-1: the new direct call counts immediately in the old C1 reader.
        # F-AGT-4: exact distinct voices let a lens mute either named mod alone.
        before_reserved = page(preview, 'api.current', {'space': SPACE, 'kinds': [SCORE], 'subjects': [subject]})
        assert mcp(preview, 's626-source-refusal', {'space': SPACE, 'subject': subject}) == ['error:invalid_source'] * 2
        assert page(preview, 'api.current', {'space': SPACE, 'kinds': [SCORE], 'subjects': [subject]}) == before_reserved
        first_agent = mcp(preview, 's626-state-as', {'space': SPACE, 'subject': subject, 'voice': 'agent', 'named-mod': 'local/triage', 'value': [11]})
        second_agent = mcp(preview, 's626-state-as', {'space': SPACE, 'subject': subject, 'voice': 'agent', 'named-mod': 'local/ranking', 'value': [12]})
        as_self = mcp(preview, 's626-state-as', {'space': SPACE, 'subject': subject, 'voice': 'self', 'named-mod': 'local/triage', 'value': [13]})
        assert all(id.startswith('a:') for id in (first_agent, second_agent, as_self))
        assert IDENTITY in page(preview, 'owner.self-state-access', {'space': SPACE})
        rows = page(preview, 'api.current', {'space': SPACE, 'kinds': [SCORE], 'subjects': [subject]})
        by_voice = {row['voice']: row for row in rows}
        assert by_voice['agent:' + IDENTITY + '/for:local/triage']['id'] == first_agent
        assert by_voice['agent:' + IDENTITY + '/for:local/ranking']['id'] == second_agent
        assert by_voice['self']['id'] == as_self and by_voice['self']['value'] == [13]
        attribution = page(preview, 'api.attributions', {'space': SPACE, 'ids': [first_agent, second_agent, as_self]})
        assert {(row['id'], row['stated-by'], row['named-mod']) for row in attribution} == {
            (first_agent, IDENTITY, 'local/triage'), (second_agent, IDENTITY, 'local/ranking'), (as_self, IDENTITY, 'local/triage')}
        assert set(mcp(preview, 's626-attributions', {'space': SPACE, 'ids': [first_agent, second_agent, as_self]})) == {
            f'{first_agent}|{IDENTITY}|local/triage', f'{second_agent}|{IDENTITY}|local/ranking', f'{as_self}|{IDENTITY}|local/triage'}
        restated_agent = mcp(preview, 's626-state-as', {'space': SPACE, 'subject': subject, 'voice': 'agent', 'named-mod': 'local/triage', 'value': [14]})
        rows = page(preview, 'api.current', {'space': SPACE, 'kinds': [SCORE], 'subjects': [subject]})
        by_voice = {row['voice']: row['id'] for row in rows}
        assert by_voice['agent:' + IDENTITY + '/for:local/triage'] == restated_agent != first_agent
        assert by_voice['agent:' + IDENTITY + '/for:local/ranking'] == second_agent
        page_self = page(preview, 'api.state', {'space': SPACE, 'subject': subject, 'kind': SCORE,
            'value': [15], 'basis': 'opinion', 'prov': {'source': 'page'}, 'voice': 'self'})
        rows = page(preview, 'api.current', {'space': SPACE, 'kinds': [SCORE], 'subjects': [subject]})
        assert next(row for row in rows if row['voice'] == 'self')['id'] == page_self
        mod_self_again = mcp(preview, 's626-state-as', {'space': SPACE, 'subject': subject, 'voice': 'self', 'named-mod': None, 'value': [16]})
        rows = page(preview, 'api.current', {'space': SPACE, 'kinds': [SCORE], 'subjects': [subject]})
        assert next(row for row in rows if row['voice'] == 'self')['id'] == mod_self_again
        assert mcp(preview, 's626-retract-as', {'space': SPACE, 'subject': subject, 'voice': 'agent', 'named-mod': 'local/triage'}) == 'ok'
        rows = page(preview, 'api.current', {'space': SPACE, 'kinds': [SCORE], 'subjects': [subject]})
        assert second_agent in {row['id'] for row in rows} and restated_agent not in {row['id'] for row in rows}
        assert mcp(preview, 's626-retract-as', {'space': SPACE, 'subject': subject, 'voice': 'self', 'named-mod': None}) == 'ok'
        rows = page(preview, 'api.current', {'space': SPACE, 'kinds': [SCORE], 'subjects': [subject]})
        assert all(row['voice'] != 'self' for row in rows)
        # F-SHR-3: direct self statements in a shared space never reach the log.
        assert mcp(preview, 's626-state-as', {'space': 'shared:refused', 'subject': subject, 'voice': 'self', 'named-mod': None, 'value': [1]}) == 'error:agent_voice_not_shared'
        assert mcp(preview, 's626-retract-as', {'space': 'shared:refused', 'subject': subject, 'voice': 'self', 'named-mod': None}) == 'error:agent_voice_not_shared'
        # F-AGT-7 / F-SAF-1: one bounded agent set changes once, then repeats without an event.
        x = page(preview, 'api.subject', {'space': SPACE, 'kind': ITEM, 'title': 'set x', 'body': '', 'refs': [subject]})
        y = page(preview, 'api.subject', {'space': SPACE, 'kind': ITEM, 'title': 'set y', 'body': '', 'refs': [subject]})
        def set_entry(item, value):
            return {'subject': item, 'kind': SCORE, 'value': [value], 'basis': 'opinion', 'source': 's646'}
        def replace(entries, kinds=None, within=subject, space=SPACE, named='local/triage'):
            return mcp(preview, 's646-replace', {'space': space, 'within': within, 'kinds': [SCORE] if kinds is None else kinds,
                'entries': entries, 'named-mod': named})
        before_event = mcp(preview, 'changed-count')
        first = replace([set_entry(x, 1), set_entry(y, 2)])
        assert (first['stated'], first['retracted'], first['unchanged'], first['error']) == (2, 0, 0, None), first
        assert mcp(preview, 'changed-count') == before_event + 1
        marker = mcp(preview, 'c1-spaces')['marker']
        repeat = replace([set_entry(x, 1), set_entry(y, 2)])
        assert repeat['ids'] == first['ids'] and repeat['unchanged'] == 2 and repeat['stated'] == 0, repeat
        assert mcp(preview, 'changed-count') == before_event + 1
        assert mcp(preview, 'c1-spaces', {'marker': marker})['spaces'] == []
        for bad, code in [([set_entry(subject, 1)], 'subject_outside_scope'),
                          ([set_entry(x, 1), set_entry(x, 2)], 'duplicate_entry'),
                          ([{**set_entry(x, 1), 'source': 'agent-assisted:a:1'}], 'invalid_source')]:
            assert replace(bad)['error'] == code
        assert replace([set_entry(x, 1)], kinds=[])['error'] == 'kind_not_listed'
        assert replace([set_entry(x, 1)], space='shared:refused')['error'] == 'agent_voice_not_shared'
        assert mcp(preview, 'changed-count') == before_event + 1
        updated = replace([set_entry(x, 3)])
        assert (updated['stated'], updated['retracted'], updated['unchanged']) == (1, 1, 0), updated
        assert updated['ids'][0] != first['ids'][0]
        rows = page(preview, 'api.current', {'space': SPACE, 'kinds': [SCORE], 'subjects': [x, y]})
        assert {row['subject'] for row in rows if row['voice'] == 'agent:' + IDENTITY + '/for:local/triage'} == {x}
        single = mcp(preview, 's626-state-as', {'space': SPACE, 'subject': x, 'voice': 'agent', 'named-mod': 'local/triage', 'value': [9]})
        marker = mcp(preview, 'c1-spaces')['marker']
        count = mcp(preview, 'changed-count')
        assert mcp(preview, 's626-state-as', {'space': SPACE, 'subject': x, 'voice': 'agent', 'named-mod': 'local/triage', 'value': [9]}) == single
        assert mcp(preview, 'changed-count') == count and mcp(preview, 'c1-spaces', {'marker': marker})['spaces'] == []
        assert mcp(preview, 's626-retract-as', {'space': SPACE, 'subject': y, 'voice': 'agent', 'named-mod': 'local/triage'}) == 'ok'
        assert mcp(preview, 'changed-count') == count
        before_withdraw = mcp(preview, 'c1-spaces')['marker']
        page(preview, 'owner.withdraw', {'space': SPACE, 'identity': IDENTITY})
        s626_refused(preview, subject, 'not_granted')
        after_withdraw = mcp(preview, 'c1-spaces', {'marker': before_withdraw})
        assert after_withdraw['error'] is None and after_withdraw['reread-all'] and after_withdraw['spaces'] == sorted([LEAK, demo_space]), after_withdraw
        assert mcp(preview, 'refusal-codes', {'space': SPACE, 'subject': subject}) == ['not_granted'] * 10
        assert mcp(preview, 'denied', {'space': SPACE}), 'withdrawal did not apply to next call'
        page(preview, 'owner.remove', {'identity': IDENTITY})
        assert mcp(preview, 'refusal-codes', {'space': SPACE, 'subject': subject}) == ['not_declared'] * 10
        # S522 AC1 / F-ATT-1: concurrent requests preserve every entry and
        # return C1 ids. Watane rc.9 runs calls to this mod one at a time.
        def overlapping_state(index):
            return page(preview, 'api.state', {'space': SPACE, 'subject': subject, 'kind': SCORE,
                'value': [index], 'basis': 'opinion', 'prov': {'source': f's522:{index}'},
                'voice': 'self'})
        with ThreadPoolExecutor(max_workers=2) as pool:
            overlap_ids = list(pool.map(overlapping_state, range(16)))
        assert len(set(overlap_ids)) == 16, overlap_ids
        history = page(preview, 'api.history', {'space': SPACE, 'kinds': [SCORE], 'subjects': [subject]})
        assert set(overlap_ids) <= {entry['attitude']['id'] for entry in history}, history
        print('conformance: live attitudes provider, subject refs, access, leak, history and relay checks passed')
    finally:
        if preview is not None:
            subprocess.run(['watane-dev', 'serve', '--stop', '--dir', FIXTURE], cwd=ROOT, check=True, stdout=subprocess.DEVNULL)


if __name__ == '__main__':
    main()
