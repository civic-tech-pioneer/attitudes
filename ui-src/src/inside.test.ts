/** S311-2 unit tests of the attitude layer's own aggregates, owned by design/TECHNICAL.md section 6 ("Inside view"). */
import { expect, test } from 'vitest';
import { attitudeRows, lensFilter, lensName, spaceGraph, type Attitude } from './inside';

const row = (id: string, kind: string, voice: string, basis: string): Attitude => ({ id, space: 's', author: voice === 'self' ? 'self' : 'local/probe', voice, subject: 'item:1', kind, value: [1], basis, prov: { capability: 'local/probe', source: 'page' }, seq: 1, state: 'stated' });
const rows = [
  row('a1', 'local/probe#rating.score', 'self', 'opinion'),
  row('a2', 'local/probe#rating.score', 'agent:local/probe/rater/x', 'assessment'),
  row('a3', 'local/probe#rank.order', 'agent:local/probe', 'opinion'),
  row('a4', 'local/other#vote', 'self', 'assessment'),
];

test('ac3_lens_filter_counts_people_agents_opinions_assessments', () => {
  expect(lensFilter(rows, { voices: 'both', basis: 'both' }).map(r => r.id)).toEqual(['a1', 'a2', 'a3', 'a4']);
  expect(lensFilter(rows, { voices: 'people', basis: 'both' }).map(r => r.id)).toEqual(['a1', 'a4']);
  expect(lensFilter(rows, { voices: 'agents', basis: 'opinion' }).map(r => r.id)).toEqual(['a3']);
  expect(lensName({ voices: 'agents', basis: 'opinion' })).toBe('agents, opinions');
});

test('ac2_space_graph_counts_kinds_sums_capabilities_and_the_space', () => {
  const { nodes, behind } = spaceGraph(rows, { voices: 'people', basis: 'both' }, { space: 9 });
  expect(nodes.map(node => [node.id, node.reads, node.value])).toEqual([
    ['kind:local/other#vote', ['local/other#vote'], 1],
    ['kind:local/probe#rank.order', ['local/probe#rank.order'], 0],
    ['kind:local/probe#rating.score', ['local/probe#rating.score'], 1],
    ['cap:local/other', ['kind:local/other#vote'], 1],
    ['cap:local/probe', ['kind:local/probe#rank.order', 'kind:local/probe#rating.score'], 1],
    ['space', ['cap:local/other', 'cap:local/probe'], 2],
  ]);
  expect(nodes.find(node => node.id === 'space')?.previous).toBe(9);
  expect(nodes[2].label).toBe('rating.score');
  expect(behind['cap:local/probe'].map(r => r.id)).toEqual(['a1']);
  // F-AGG-1: the same inputs and lens produce the same aggregate readings on a second home, which may hold them in another order.
  expect(spaceGraph([...rows].reverse(), { voices: 'people', basis: 'both' }, {}).nodes.map(node => [node.id, node.reads, node.value]))
    .toEqual(nodes.map(node => [node.id, node.reads, node.value]));
  // F-AGG-4 (first sentence; a value from another capability entering only as a stated attitude with its source
  // in provenance is not pinned here): a capability node counts only its own kinds' rows; another capability enters the space above it.
  expect(behind['cap:local/probe'].every(row => row.kind.startsWith('local/probe#'))).toBe(true);
  expect(nodes.find(node => node.id === 'space')?.reads).toEqual(['cap:local/other', 'cap:local/probe']);
  expect(nodes.filter(node => node.reads.includes('cap:local/other')).map(node => node.id)).toEqual(['space']);
});

test('ac6_attitude_rows_use_subject_titles_and_provenance', () => {
  // F-APP-2 (part: the row's fields; its history is pinned in logic/src/history.rs, the object's subjects are not): a row behind a value names author, voice, basis, state and provenance.
  expect(attitudeRows([rows[1]], { 'item:1': 'Release' })).toEqual([{ subject: 'Release', author: 'local/probe', voice: 'agent:local/probe/rater/x', basis: 'assessment', state: 'stated', provenance: 'local/probe: page' }]);
  expect(attitudeRows([rows[1]], {})[0].subject).toBe('item:1');
});

test('ac3_f_shw_9_people_first_names_the_lens_and_keeps_both_voice_types', () => {
  const lens = { voices: 'people-first', basis: 'both' } as const;
  // F-SHW-9: the owner page names the selected kit choice.
  expect(lensName(lens)).toBe('people first, opinions and assessments');
  expect(lensFilter(rows, lens).map(row => row.id)).toEqual(['a1', 'a2', 'a3', 'a4']);
  expect(spaceGraph(rows, lens, {}).nodes.find(node => node.id === 'space')?.value).toBe(4);
});
