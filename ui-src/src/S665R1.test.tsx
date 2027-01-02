/** S665 round-one review and #263 regressions, owned by design/store/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

afterEach(() => { document.body.replaceChildren(); history.replaceState(null, '', '/'); });

const row = (reads: string[], writes: string[], approvedReads: string[] = [], approvedWrites: string[] = []) => ({
  identity: 'local/probe', 'declared-reads': reads, 'declared-writes': writes,
  'approved-reads': approvedReads, 'approved-writes': approvedWrites,
});

test('regress_S665_reads_only_approval_is_not_shown_as_a_fresh_ask', async () => {
  const kinds = ['local/probe#rating.score', 'local/probe#rating.todo', 'local/probe#subject.item'];
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: [row(kinds, kinds, kinds)] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const card = () => host.querySelector('article[data-identity="local/probe"]') as HTMLElement;
  await vi.waitFor(() => expect(card()).not.toBeNull());
  expect(card().querySelector('.asks')?.textContent ?? '').not.toContain('Read its own');
  expect(card().textContent).toContain('Already approved');
  dispose();
});

test('s665_r1_f11_automatic_focus_ignores_old_enter_and_fresh_press_acknowledges', async () => {
  let access = row(['local/probe#one'], []);
  let changed = () => {};
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: [access] } : { ok: [] }, on: (handler: (event: { type: string }) => void) => { changed = () => handler({ type: 'changed' }); } } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const approve = () => host.querySelector('[data-focus="access:local/probe:approve-all"]') as HTMLButtonElement;
  await vi.waitFor(() => expect(approve()).not.toBeNull());
  approve().focus();
  access = row(['local/probe#one', 'local/probe#two'], []);
  changed();
  const note = () => host.querySelector('[data-focus="access:local/probe:acknowledge"]') as HTMLButtonElement;
  await vi.waitFor(() => expect(document.activeElement).toBe(note()));
  for (const repeat of [false, true]) {
    const event = new KeyboardEvent('keydown', { key: 'Enter', repeat, bubbles: true, cancelable: true });
    note().dispatchEvent(event);
    expect(event.defaultPrevented).toBe(true);
    expect(host.textContent).toContain('This request changed');
  }
  await new Promise(resolve => setTimeout(resolve, 350));
  const fresh = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true });
  note().dispatchEvent(fresh);
  expect(fresh.defaultPrevented).toBe(false);
  note().click();
  expect(host.textContent).toContain('Nothing was approved yet');
  dispose();
});

test('s665_r1_263_approved_only_card_has_no_new_ask_or_main_approve', async () => {
  const kind = 'local/probe#rating.score';
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: [row([kind], [], [kind])] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('article[data-identity="local/probe"]')).not.toBeNull());
  expect(host.querySelector('section[aria-labelledby="access-title"] > p')?.textContent).not.toContain('asks for access');
  expect(host.querySelector('article[data-identity="local/probe"] .asks')).toBeNull();
  expect(host.querySelector('[data-focus="access:local/probe:approve-all"]')).toBeNull();
  expect(host.querySelector('article[data-identity="local/probe"]')?.textContent).toContain('Already approved');
  dispose();
});

test('s665_r1_263_approve_all_keeps_already_approved_reads', async () => {
  const read = 'local/probe#rating.score';
  const write = 'local/probe#rating.todo';
  const approvals: unknown[] = [];
  window.watane = { call: async (name: string, args: unknown) => {
    if (name === 'owner.access') return { ok: [row([read], [write], [read])] };
    if (name === 'owner.approve') { approvals.push(args); return { ok: null }; }
    return { ok: [] };
  }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const button = () => host.querySelector('[data-focus="access:local/probe:approve-all"]') as HTMLButtonElement;
  await vi.waitFor(() => expect(button()).not.toBeNull());
  button().click();
  await vi.waitFor(() => expect(approvals).toHaveLength(1));
  expect(approvals[0]).toMatchObject({ reads: [read], writes: [write] });
  dispose();
});

test('s665_r1_p17_bare_kind_by_page_has_no_full_names', async () => {
  const kind = 'rating.score';
  const statement = { id: 'a:1', space: 'default', subject: 's:1', kind, author: 'self', voice: 'self', basis: 'opinion', value: [1], seq: 1, state: 'stated', prov: { capability: 'page', source: 'direct' } };
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: [row([kind], [])] } : name === 'api.current' ? { ok: [statement] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('.attitude-list article')).not.toBeNull());
  expect(host.querySelector('.attitude-list details.full-names')).toBeNull();
  dispose();
});
