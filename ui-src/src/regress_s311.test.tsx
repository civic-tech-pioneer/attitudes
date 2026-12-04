/** S311-2 page acceptance: the inside view, a selected node, the attitude list and the legend on the attitudes page; owned by design/TECHNICAL.md section 6 ("Inside view"). */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';
import type { Attitude } from './inside';

const SCORE = 'local/probe#rating.score';
const ORDER = 'local/probe#rank.order';
const at = (id: string, kind: string, voice: string, basis: string, author = voice === 'self' ? 'self' : 'local/probe'): Attitude =>
  ({ id, space: 'default', author, voice, subject: 'item:1', kind, value: [3], basis, prov: { capability: 'local/probe', source: `src-${id}` }, seq: 1, state: 'stated' });

let listeners: ((event: { type: string }) => void)[] = [];
const host = (current: () => Attitude[] | { err: string }, calls: string[] = [], get?: () => { err: string }) => {
  listeners = [];
  window.watane = {
    call: async (name, args) => {
      calls.push(name);
      if (name === 'api.drafts' || name === 'api.roles') return { ok: [] };
      if (name === 'owner.access') return { ok: [{ identity: 'local/probe', 'declared-reads': [SCORE, ORDER], 'declared-writes': [SCORE], 'approved-reads': [SCORE], 'approved-writes': [] }] };
      if (name === 'api.current') { const rows = current(); return Array.isArray(rows) ? { ok: rows } : rows; }
      if (name === 'api.get' && get) return get();
      if (name === 'api.get') return { ok: { title: `Title of ${(args as { id: string }).id}` } };
      return { ok: null };
    },
    on: handler => { listeners.push(handler); },
  };
  const root = document.createElement('div'); document.body.append(root);
  return { root, dispose: render(() => <App />, root) };
};
const button = (label: string | RegExp) => Array.from(document.querySelectorAll('button')).find(node => typeof label === 'string' ? node.textContent === label : label.test(node.textContent ?? '')) as HTMLButtonElement;
const value = (id: string) => document.querySelector(`[data-node="${id}"] .kit-sr`)?.textContent;
const choose = (label: string, option: string) => { const select = document.querySelector(`select[aria-label="${label}"]`) as HTMLSelectElement; select.value = option; select.dispatchEvent(new Event('change', { bubbles: true })); };

afterEach(() => { document.body.replaceChildren(); localStorage.clear(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });
/** Holds every animation frame, so a gliding value stays at the value it glides from. */
const holdFrames = () => {
  vi.stubGlobal('requestAnimationFrame', () => 1);
  vi.stubGlobal('cancelAnimationFrame', () => {});
};
const shownAt = (id: string) => document.querySelector(`[data-node="${id}"] .kit-value-number`)?.textContent;

test('ac1_ac2_inside_view_counts_kinds_capability_and_space_over_declared_kinds', async () => {
  const calls: string[] = [];
  const { dispose } = host(() => [at('a1', SCORE, 'self', 'opinion'), at('a2', SCORE, 'agent:local/probe/rater/x', 'assessment'), at('a3', ORDER, 'agent:local/probe', 'opinion')], calls);
  await vi.waitFor(() => expect(value('space')).toBe('Space: 3'));
  expect(calls).toContain('api.get');
  expect(value(`kind:${SCORE}`)).toBe('rating.score: 2');
  expect(value(`kind:${ORDER}`)).toBe('rank.order: 1');
  expect(value('cap:local/probe')).toBe('local/probe: 3');
  expect(Array.from(document.querySelectorAll('path[data-edge]')).map(path => path.getAttribute('data-edge'))).toContain(`kind:${SCORE}->cap:local/probe`);
  expect(document.querySelector(`.kit-input[data-node="${SCORE}"]`)).not.toBeNull();
  dispose();
});

test('ac1_a_failed_current_reports_in_place_and_leaves_actions_working', async () => {
  const { dispose } = host(() => ({ err: 'corrupt_store' }));
  await vi.waitFor(() => expect(document.querySelector('.space-view [role="alert"]')?.textContent).toContain('Attitudes could not be loaded'));
  expect(button('Approve selected').disabled).toBe(false);
  expect(document.querySelector('main > [role="alert"]')).toBeNull();
  dispose();
});

test('ac1_r1_a_failed_subject_read_reports_in_place_not_the_subject_id', async () => {
  const { dispose } = host(() => [at('a1', SCORE, 'self', 'opinion')], [], () => ({ err: 'corrupt_store' }));
  await vi.waitFor(() => expect(document.querySelector('.space-view [role="alert"]')?.textContent).toContain('Attitudes could not be loaded'));
  expect(button('Approve selected').disabled).toBe(false);
  expect(document.querySelector('main > [role="alert"]')).toBeNull();
  dispose();
});

test('F-AGG-2 F-SHW-4 ac3_ac6_lens_changes_counts_and_the_sortable_list', async () => {
  const { dispose } = host(() => [at('a1', SCORE, 'self', 'opinion', 'Zed'), at('a2', SCORE, 'agent:local/probe/rater/x', 'assessment', 'Amy')]);
  await vi.waitFor(() => expect(value('space')).toBe('Space: 2'));
  const list = () => Array.from(document.querySelectorAll('.attitude-list > li strong')).map(cell => cell.textContent);
  expect(list()).toEqual(['Zed', 'Amy']);
  expect(document.querySelector('.attitude-list > li h3')?.textContent).toBe('Title of item:1');
  button(/sort by author/i).click();
  expect(list()).toEqual(['Amy', 'Zed']);
  choose('Voices', 'people');
  await vi.waitFor(() => expect(value('space')).toBe('Space: 1'));
  expect(list()).toEqual(['Zed']);
  choose('Voices', 'agents'); choose('Basis', 'opinion');
  await vi.waitFor(() => expect(value('space')).toBe('Space: 0'));
  expect(document.querySelector('.attitude-list')).toBeNull();
  expect(document.querySelector('.space-view')?.textContent).toContain('No stated attitudes under this lens.');
  dispose();
});

test('ac4_a_changed_event_flows_a_new_attitude_into_its_node_but_the_first_load_does_not', async () => {
  let rows = [at('a1', SCORE, 'self', 'opinion')];
  const { dispose } = host(() => rows);
  await vi.waitFor(() => expect(value('space')).toBe('Space: 1'));
  expect(document.querySelectorAll('.kit-dot')).toHaveLength(0);
  rows = [...rows, at('a2', SCORE, 'agent:local/probe/rater/x', 'assessment')];
  listeners.forEach(listener => listener({ type: 'changed' }));
  await vi.waitFor(() => expect(value('space')).toBe('Space: 2'));
  expect(document.querySelectorAll('.kit-dot')).toHaveLength(1);
  expect(document.querySelector(`path[data-edge="${SCORE}->kind:${SCORE}"]`)?.classList.contains('kit-edge-live')).toBe(true);
  dispose();
});

test('S353-1 ac3 F-SHW-2 #48: a node on the page glides from its previous value after a changed event', async () => {
  holdFrames();
  let rows = [at('a1', SCORE, 'self', 'opinion')];
  const { dispose } = host(() => rows);
  await vi.waitFor(() => expect(value('space')).toBe('Space: 1'));
  expect(shownAt('space')).toBe('1');
  rows = [...rows, at('a2', SCORE, 'agent:local/probe/rater/x', 'assessment')];
  listeners.forEach(listener => listener({ type: 'changed' }));
  await vi.waitFor(() => expect(value('space')).toBe('Space: 2'));
  // F-SHW-2: the page hands each node its last value, so the shown number starts its glide there.
  expect(shownAt('space')).toBe('1');
  expect(shownAt(`kind:${SCORE}`)).toBe('1');
  dispose();
});

test('S353-1 ac4 F-SHW-4: switching the lens animates the change from the value under the earlier lens', async () => {
  holdFrames();
  const { dispose } = host(() => [at('a1', SCORE, 'self', 'opinion'), at('a2', SCORE, 'agent:local/probe/rater/x', 'assessment')]);
  await vi.waitFor(() => expect(value('space')).toBe('Space: 2'));
  expect(shownAt('space')).toBe('2');
  choose('Voices', 'people');
  await vi.waitFor(() => expect(value('space')).toBe('Space: 1'));
  // F-SHW-4: the switch glides each node from its value under the earlier lens.
  expect(shownAt('space')).toBe('2');
  expect(shownAt(`kind:${SCORE}`)).toBe('2');
  dispose();
});

test('ac5_selecting_a_node_shows_its_value_under_the_lens_and_the_attitudes_behind_it', async () => {
  const { dispose } = host(() => [at('a1', SCORE, 'self', 'opinion'), at('a3', ORDER, 'agent:local/probe', 'opinion')]);
  await vi.waitFor(() => expect(value('space')).toBe('Space: 2'));
  const node = document.querySelector(`button[data-node="kind:${SCORE}"]`) as HTMLButtonElement;
  node.focus(); node.click();
  const detail = () => document.querySelector('.node-detail') as HTMLElement;
  await vi.waitFor(() => expect(detail()).not.toBeNull());
  expect(node.getAttribute('aria-pressed')).toBe('true');
  expect(detail().querySelector('h3')?.textContent).toBe('rating.score');
  // F-AGG-2: the selected aggregate shows which lens it used.
  expect(detail().textContent).toContain('Under the lens: people and agents, opinions and assessments');
  expect(detail().textContent).toContain('rating.score: 1');
  expect(detail().querySelectorAll('tbody tr')).toHaveLength(1);
  expect(detail().textContent).toContain('local/probe: src-a1');
  dispose();
});

test('S353-1 ac5 F-SHW-3 #49: a selected node follows a lens change in its value, lens name and rows', async () => {
  const { dispose } = host(() => [at('a1', SCORE, 'self', 'opinion'), at('a2', SCORE, 'agent:local/probe/rater/x', 'assessment')]);
  await vi.waitFor(() => expect(value('space')).toBe('Space: 2'));
  (document.querySelector(`button[data-node="kind:${SCORE}"]`) as HTMLButtonElement).click();
  const detail = () => document.querySelector('.node-detail') as HTMLElement;
  await vi.waitFor(() => expect(detail()?.querySelectorAll('tbody tr')).toHaveLength(2));
  choose('Voices', 'agents');
  await vi.waitFor(() => expect(detail().textContent).toContain('Under the lens: agents, opinions and assessments'));
  expect(detail().querySelector('.kit-sr')?.textContent).toBe('rating.score: 1');
  expect(detail().querySelectorAll('tbody tr')).toHaveLength(1);
  expect(detail().textContent).toContain('local/probe: src-a2');
  choose('Basis', 'opinion');
  await vi.waitFor(() => expect(detail().textContent).toContain('No attitudes behind this value under this lens.'));
  expect(detail().querySelector('table')).toBeNull();
  dispose();
});

test('ac6_ac7_an_empty_space_has_a_note_no_table_and_a_legend_in_the_header', async () => {
  const { dispose } = host(() => []);
  await vi.waitFor(() => expect(value('space')).toBe('Space: 0'));
  expect(document.querySelector('.space-view')?.textContent).toContain('No stated attitudes in this space yet.');
  expect(document.querySelector('table')).toBeNull();
  expect(document.querySelector('header .kit-legend button')?.textContent).toBe('How to read this');
  dispose();
});
