/** S394 one-click approval of a capability's requested kinds, owned by design/TECHNICAL.md section 7. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

afterEach(() => { document.body.replaceChildren(); localStorage.clear(); });

type Row = { identity: string; 'declared-reads': string[]; 'declared-writes': string[]; 'approved-reads': string[]; 'approved-writes': string[] };

const mount = (rows: Row[]) => {
  const calls: { name: string; args: unknown }[] = [];
  window.watane = { call: async (name, args) => {
    calls.push({ name, args });
    if (name === 'owner.access') return { ok: rows };
    if (name === 'owner.approve') {
      const { identity, reads, writes } = args as { identity: string; reads: string[]; writes: string[] };
      const row = rows.find(r => r.identity === identity);
      if (row) { row['approved-reads'] = reads; row['approved-writes'] = writes; }
      return { ok: null };
    }
    if (name === 'api.drafts' || name === 'api.roles' || name === 'api.claims') return { ok: [] };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const card = (identity: string) => Array.from(host.querySelectorAll('section[aria-labelledby="access-title"] article')).find(a => a.querySelector('.full')?.textContent === identity) as HTMLElement;
  const button = (identity: string, label: string) => Array.from(card(identity).querySelectorAll('button')).find(b => b.textContent === label) as HTMLButtonElement;
  return { calls, host, dispose, card, button };
};

const deliberation = (): Row => ({ identity: 'local/deliberation', 'declared-reads': ['local/deliberation#a', 'local/rating#score'], 'declared-writes': ['local/deliberation#b'], 'approved-reads': [], 'approved-writes': [] });
const other = (): Row => ({ identity: 'local/other', 'declared-reads': ['local/other#x'], 'declared-writes': [], 'approved-reads': [], 'approved-writes': [] });

test('ac1_F_SAF_1_approve_all_requested_grants_exactly_the_declared_kinds', async () => {
  const { calls, host, dispose, button } = mount([deliberation(), other()]);
  await vi.waitFor(() => expect(button('local/deliberation', 'Approve all of this')?.disabled).toBe(false));
  button('local/deliberation', 'Approve all of this').click();
  await vi.waitFor(() => expect(host.textContent).toContain('Approved all requested access for “Deliberation” (A build of your own · your build) in default.'));
  const approvals = calls.filter(call => call.name === 'owner.approve');
  expect(approvals).toEqual([{ name: 'owner.approve', args: { space: 'default', identity: 'local/deliberation', reads: ['local/deliberation#a', 'local/rating#score'], writes: ['local/deliberation#b'] } }]);
  dispose();
});

test('ac2_F_SAF_1_nothing_is_granted_before_the_click', async () => {
  const { calls, dispose, card, button } = mount([deliberation()]);
  await vi.waitFor(() => expect(button('local/deliberation', 'Approve all of this')?.disabled).toBe(false));
  expect(calls.some(call => call.name === 'owner.approve')).toBe(false);
  expect(Array.from(card('local/deliberation').querySelectorAll<HTMLInputElement>('input[type="checkbox"]')).map(box => box.checked)).toEqual([false, false, false]);
  dispose();
});

test('ac3_F_SAF_1_approve_selected_still_grants_a_partial_subset', async () => {
  const { calls, host, dispose, card, button } = mount([deliberation()]);
  await vi.waitFor(() => expect(button('local/deliberation', 'Approve all of this')?.disabled).toBe(false));
  card('local/deliberation').querySelector<HTMLInputElement>('input[type="checkbox"]')!.click();
  await vi.waitFor(() => expect(button('local/deliberation', 'Approve selected').disabled).toBe(false));
  button('local/deliberation', 'Approve selected').click();
  await vi.waitFor(() => expect(host.textContent).toContain('Approved access for “Deliberation” (A build of your own · your build) in default.'));
  expect(calls.filter(call => call.name === 'owner.approve').map(call => call.args)).toEqual([{ space: 'default', identity: 'local/deliberation', reads: ['local/deliberation#a'], writes: [] }]);
  dispose();
});

test('ac4_F_SAF_1_approve_all_is_disabled_for_an_unloaded_space_or_empty_declaration', async () => {
  const empty: Row = { identity: 'local/empty', 'declared-reads': [], 'declared-writes': [], 'approved-reads': [], 'approved-writes': [] };
  const { host, dispose, button } = mount([deliberation(), empty]);
  await vi.waitFor(() => expect(button('local/deliberation', 'Approve all of this')?.disabled).toBe(false));
  expect(button('local/empty', 'Approve all of this')).toBeUndefined();
  const input = host.querySelector('#space') as HTMLInputElement;
  input.value = 'elsewhere'; input.dispatchEvent(new Event('input', { bubbles: true }));
  await vi.waitFor(() => expect(button('local/deliberation', 'Approve all of this').disabled).toBe(true));
  dispose();
});
