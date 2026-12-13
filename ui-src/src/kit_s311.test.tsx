/** S311-1 kit acceptance: AggregateValue, Legend, sortable AttitudeTable, the InsideView graph; owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { createSignal } from 'solid-js';
import { render } from 'solid-js/web';
import { AggregateValue, AttitudeTable, InsideView, Legend, type AttitudeRow, type Flow } from './kit';

const mount = (view: () => unknown) => {
  const host = document.createElement('div');
  document.body.append(host);
  const dispose = render(view as never, host);
  return { host, dispose };
};
const reduceMotion = (reduce: boolean) => {
  window.matchMedia = ((query: string) => ({ matches: reduce && query.includes('reduce'), media: query, addEventListener() {}, removeEventListener() {} })) as never;
};
const rows: AttitudeRow[] = [
  { subject: 'Release', author: 'Bo', voice: 'self', basis: 'opinion', state: 'stated', provenance: 'rating: page' },
  { subject: 'Release', author: 'Ada', voice: 'agent:local/rating/rater/careful', basis: 'assessment', state: 'stated', provenance: 'rating: session:1' },
  { subject: 'Bridge', author: 'Cy', voice: 'self', basis: 'opinion', state: 'stated', provenance: 'ranking: page' },
];
const shown = (host: HTMLElement) => host.querySelector('.kit-value-number')?.textContent;

afterEach(() => { document.body.replaceChildren(); reduceMotion(false); vi.useRealTimers(); vi.unstubAllGlobals(); });

test('F-SHW-2_ac1_aggregate_value_glides_from_previous_and_names_the_final_value', async () => {
  vi.useRealTimers();
  // Supply an advancing frame clock even when another parallel test stubs rAF.
  vi.stubGlobal('requestAnimationFrame', (frame: FrameRequestCallback) => window.setTimeout(() => frame(performance.now()), 16));
  vi.stubGlobal('cancelAnimationFrame', (handle: number) => clearTimeout(handle));
  reduceMotion(false);
  const [value, setValue] = createSignal(7);
  const { host, dispose } = mount(() => <AggregateValue label="Mean" value={value()} previous={3} />);
  expect(shown(host)).toBe('3');
  expect(host.textContent).toContain('Mean: 7');
  await vi.waitFor(() => expect(shown(host)).toBe('7'), { timeout: 1500 });
  setValue(2);
  await new Promise(resolve => setTimeout(resolve, 40));
  expect(Number(shown(host))).toBeGreaterThan(2);
  expect(host.textContent).toContain('Mean: 2');
  await vi.waitFor(() => expect(shown(host)).toBe('2'), { timeout: 1500 });
  dispose();
});

test('ac1_aggregate_value_jumps_under_reduced_motion', () => {
  reduceMotion(true);
  const { host, dispose } = mount(() => <AggregateValue label="Mean" value={7} previous={3} />);
  expect(shown(host)).toBe('7');
  dispose();
});

test('F-SHW-3 F-AGG-3 ac2_aggregate_value_opens_the_attitudes_behind_it', () => {
  const { host, dispose } = mount(() => <><AggregateValue label="Mean" value={2} rows={rows} /><AggregateValue label="Bare" value={4} /></>);
  const buttons = host.querySelectorAll('button');
  expect(buttons).toHaveLength(1);
  const open = buttons[0];
  expect(open.getAttribute('aria-expanded')).toBe('false');
  expect(host.querySelector('table')).toBeNull();
  open.click();
  expect(open.getAttribute('aria-expanded')).toBe('true');
  const panel = document.getElementById(open.getAttribute('aria-controls') ?? '');
  expect(panel?.classList.contains('kit-value-detail')).toBe(true);
  expect(panel?.querySelectorAll('tbody tr')).toHaveLength(3);
  expect(panel?.textContent).toContain('session:1');
  open.click();
  expect(host.querySelector('table')).toBeNull();
  dispose();
});

test('F-SHW-7_ac3_legend_explains_marks_and_closes_by_escape', () => {
  const { host, dispose } = mount(() => <Legend entries={[{ term: 'Pro', meaning: 'Supports its target claim.' }]} />);
  const toggle = host.querySelector('button') as HTMLButtonElement;
  expect(toggle.textContent).toBe('How to read this');
  const panel = document.getElementById(toggle.getAttribute('aria-controls') ?? '') as HTMLElement;
  expect(panel.hidden).toBe(true);
  toggle.click();
  expect(toggle.getAttribute('aria-expanded')).toBe('true');
  expect(panel.hidden).toBe(false);
  const terms = Array.from(panel.querySelectorAll('dt > span:last-child')).map(term => term.textContent?.trim());
  expect(terms).toEqual(['Person', 'Agent voice', 'Opinion', 'Assessment', 'Draft', 'Stated', 'Pro']);
  expect(panel.querySelector('.kit-voice-mark-person')).not.toBeNull();
  expect(panel.querySelector('.kit-voice-mark-agent')).not.toBeNull();
  panel.querySelector('dd')?.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
  expect(toggle.getAttribute('aria-expanded')).toBe('false');
  expect(panel.hidden).toBe(true);
  expect(document.activeElement).toBe(toggle);
  dispose();
  const twice = mount(() => <><Legend /><Legend /></>);
  expect(twice.host.querySelectorAll('.kit-voice-mark-agent')).toHaveLength(2);
  twice.dispose();
});

test('F-ATT-4_ac4_attitude_table_sorts_by_author_when_sortable', () => {
  const authors = (host: HTMLElement) => Array.from(host.querySelectorAll('tbody tr td:nth-child(2) strong')).map(cell => cell.textContent);
  const { host, dispose } = mount(() => <AttitudeTable rows={rows} sortable />);
  expect(authors(host)).toEqual(['Bo', 'Ada', 'Cy']);
  const sort = Array.from(host.querySelectorAll('th button')).find(node => /sort by author/i.test(node.textContent ?? '')) as HTMLButtonElement;
  const header = sort.closest('th') as HTMLElement;
  expect(header.getAttribute('aria-sort')).toBe('none');
  sort.click();
  expect(authors(host)).toEqual(['Ada', 'Bo', 'Cy']);
  expect(header.getAttribute('aria-sort')).toBe('ascending');
  sort.click();
  expect(authors(host)).toEqual(['Cy', 'Bo', 'Ada']);
  expect(header.getAttribute('aria-sort')).toBe('descending');
  dispose();
  const plain = mount(() => <AttitudeTable rows={rows} />);
  expect(plain.host.querySelector('th button')).toBeNull();
  expect(plain.host.querySelector('th[aria-sort]')).toBeNull();
  plain.dispose();
});

test('ac1_F-ATT-4_table_uses_caller_subject_heading_and_default', () => {
  const custom = mount(() => <AttitudeTable rows={rows} subjectHeading="Item" />);
  expect(custom.host.querySelector('thead th')?.textContent).toBe('Item');
  custom.dispose();
  const standard = mount(() => <AttitudeTable rows={rows} />);
  expect(standard.host.querySelector('thead th')?.textContent).toBe('Subject');
  standard.dispose();
});

const nodes = [
  { id: 'votes', label: 'Votes', reads: ['rating/score'], value: 3 },
  { id: 'mean', label: 'Mean', reads: ['votes'], value: 4, previous: 2 },
  { id: 'split', label: 'Split', reads: ['votes', 'mean'] },
];

test('ac1_F-SHW-6_long_node_ids_keep_full_hover_text', () => {
  const id = 'a-very-long-identifier-without-breaks-0123456789';
  const { host, dispose } = mount(() => <InsideView nodes={[{ id, label: id, reads: [id + '-input'] }]} />);
  expect(host.querySelector(`[data-node="${id}"]`)?.getAttribute('title')).toBe(id);
  expect(host.querySelector(`[data-node="${id}-input"]`)?.getAttribute('title')).toBe(`${id}-input`);
  expect(host.querySelector('.kit-node-reads')?.getAttribute('title')).toBe(id + '-input');
  dispose();
});

test('ac3_truncated_node_label_has_full_hover_text', () => {
  const label = 'Weighted score with a long descriptive label';
  const { host, dispose } = mount(() => <InsideView nodes={[{ id: 'weighted', label, reads: [] }]} />);
  expect(host.querySelector('.kit-node-label')?.getAttribute('title')).toBe(label);
  dispose();
});

test('ac2_long_node_note_has_full_hover_text', () => {
  const note = 'a very long note whose ending remains available on hover';
  const { host, dispose } = mount(() => <InsideView nodes={[{ id: 'notes', label: 'Notes', reads: [], note }]} />);
  expect(host.querySelector('.kit-node-note')?.getAttribute('title')).toBe(note);
  dispose();
});

test('F-SHW-6 F-SHW-8 ac5_inside_view_draws_layers_edges_and_selects_by_keyboard', () => {
  reduceMotion(true);
  const picked: string[] = [];
  const [selected, setSelected] = createSignal<string>();
  const { host, dispose } = mount(() => <InsideView nodes={nodes} selected={selected()} onSelect={id => { picked.push(id); setSelected(id); }} inputLabel={id => id.toUpperCase()} />);
  const layers = Array.from(host.querySelectorAll('.kit-layer')).map(layer => Array.from(layer.querySelectorAll('[data-node]')).map(node => node.getAttribute('data-node')));
  expect(layers).toEqual([['rating/score'], ['votes'], ['mean'], ['split']]);
  expect(host.querySelector('.kit-input')?.textContent).toContain('RATING/SCORE');
  expect(Array.from(host.querySelectorAll('svg path[data-edge]')).map(path => path.getAttribute('data-edge'))).toEqual(['rating/score->votes', 'votes->mean', 'votes->split', 'mean->split']);
  const split = host.querySelector('button[data-node="split"]') as HTMLButtonElement;
  expect(split.textContent).toContain('reads Votes, Mean');
  expect(host.querySelector('button[data-node="mean"] .kit-value-number')?.textContent).toBe('4');
  split.focus();
  split.click();
  expect(picked).toEqual(['split']);
  expect(split.getAttribute('aria-pressed')).toBe('true');
  expect(host.querySelector('button[data-node="mean"]')?.getAttribute('aria-pressed')).toBe('false');
  dispose();
});

test('ac5_inside_view_without_on_select_has_no_buttons', () => {
  const { host, dispose } = mount(() => <InsideView nodes={nodes} />);
  expect(host.querySelectorAll('button')).toHaveLength(0);
  expect(host.textContent).toContain('Mean');
  dispose();
});

test('ac6_inside_view_flows_new_keys_once_and_never_under_reduced_motion', () => {
  reduceMotion(false);
  const [flows, setFlows] = createSignal<Flow[]>([{ key: 'old', from: 'rating/score', to: 'votes' }]);
  const { host, dispose } = mount(() => <InsideView nodes={nodes} flows={flows()} onSelect={() => {}} />);
  expect(host.querySelectorAll('.kit-dot')).toHaveLength(0);
  setFlows([...flows(), { key: 'a1', from: 'rating/score', to: 'votes' }]);
  expect(host.querySelectorAll('.kit-dot')).toHaveLength(1);
  expect(host.querySelector('path[data-edge="rating/score->votes"]')?.classList.contains('kit-edge-live')).toBe(true);
  expect(host.querySelector('[data-node="votes"]')?.classList.contains('kit-node-pulse')).toBe(true);
  setFlows([...flows()]);
  expect(host.querySelectorAll('.kit-dot')).toHaveLength(1);
  reduceMotion(true);
  setFlows([...flows(), { key: 'a2', from: 'rating/score', to: 'votes' }]);
  expect(host.querySelectorAll('.kit-dot')).toHaveLength(1);
  dispose();
});
