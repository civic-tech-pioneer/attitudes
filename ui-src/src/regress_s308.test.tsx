/** S308 owner draft-list upkeep regressions (#67 to #70, #72), owned by TECHNICAL 6. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

type Call = (name: string, args: unknown) => Promise<{ ok: unknown } | { err: string }>;
const draft = (id: string, space = 'default') => ({ id, space, subject: `s:${id}`, kind: 'local/rating#score', value: [8], basis: 'opinion', author: 'self', voice: 'agent:local/rating/rater/careful', prov: { capability: 'local/rating', source: 'test' } });
const role = (enabled: boolean) => ({ identity: 'local/rating', name: 'rater', profile: 'careful', worklist: 'w', 'item-kind': 'k', 'output-kind': 'o', basis: 'opinion', mode: 'draft', enabled });
const later = <T,>(value: T, ms: number) => new Promise<T>(resolve => setTimeout(() => resolve(value), ms));
const mount = (call: Call, on: (handler: (event: { type: string }) => void) => void = () => {}) => {
  window.watane = { call: (name, args) => name === 'owner.draft-dates' ? Promise.resolve({ ok: ['d1', 'd2', 'd3'].map(id => ({ id, 'drafted-at': null, 'replaces-self': false })) }) : call(name, args), on };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  return { host, dispose };
};
const buttons = (host: HTMLElement, text: string) => Array.from(host.querySelectorAll('button')).filter(b => b.textContent === text);
const type = (area: HTMLTextAreaElement, value: string) => { area.value = value; area.dispatchEvent(new Event('input', { bubbles: true })); };
afterEach(() => { document.body.replaceChildren(); history.replaceState(null, '', '/'); });

test('ac1_pressed_confirm_keeps_focus_while_it_runs', async () => {
  let pending = [draft('d1'), draft('d2')]; let confirms = 0;
  const { host, dispose } = mount(async (name, args) => {
    if (name === 'owner.confirm') { confirms++; const id = (args as { decisions: { id: string }[] }).decisions[0].id; pending = pending.filter(d => d.id !== id); return later({ ok: null }, 30); }
    return name === 'api.drafts' ? { ok: pending } : { ok: [] };
  });
  await vi.waitFor(() => expect(buttons(host, 'Confirm')[0]?.disabled).toBe(false));
  const [first] = buttons(host, 'Confirm');
  first.focus(); first.click();
  await new Promise(resolve => setTimeout(resolve, 5));
  expect(first.disabled).toBe(false);
  expect(first.getAttribute('aria-disabled')).toBe('true');
  expect(document.activeElement).toBe(first);
  expect(buttons(host, 'Confirm')[1].disabled).toBe(true);
  first.click();
  await vi.waitFor(() => expect(host.textContent).toContain('Draft confirmed.'));
  expect(confirms).toBe(1);
  dispose();
});

test('ac1_pressed_role_toggle_keeps_focus_while_it_runs', async () => {
  let enabled = false;
  const { host, dispose } = mount(async name => {
    if (name === 'api.roles') return { ok: [role(enabled)] };
    if (name === 'owner.enable-role') { enabled = true; return later({ ok: null }, 30); }
    return { ok: [] };
  });
  await vi.waitFor(() => expect(buttons(host, 'Enable role')[0]?.disabled).toBe(false));
  const [toggle] = buttons(host, 'Enable role');
  toggle.focus(); toggle.click();
  await new Promise(resolve => setTimeout(resolve, 5));
  expect(toggle.disabled).toBe(false);
  expect(toggle.getAttribute('aria-disabled')).toBe('true');
  expect(document.activeElement).toBe(toggle);
  await vi.waitFor(() => expect(toggle.textContent).toBe('Disable role'));
  await vi.waitFor(() => expect(document.activeElement).toBe(toggle));
  expect(toggle.getAttribute('aria-disabled')).toBeNull();
  dispose();
});

test('ac2_confirm_moves_focus_to_next_draft_then_heading', async () => {
  let pending = [draft('d1'), draft('d2'), draft('d3')];
  const { host, dispose } = mount(async (name, args) => {
    if (name === 'owner.confirm') { const id = (args as { decisions: { id: string }[] }).decisions[0].id; pending = pending.filter(d => d.id !== id); return { ok: null }; }
    return name === 'api.drafts' ? { ok: pending } : { ok: [] };
  });
  await vi.waitFor(() => expect(buttons(host, 'Confirm')).toHaveLength(3));
  await vi.waitFor(() => expect(buttons(host, 'Confirm')[0].disabled).toBe(false));
  for (const left of [2, 1]) {
    const current = buttons(host, 'Confirm')[0];
    current.focus(); current.click();
    await vi.waitFor(() => expect(buttons(host, 'Confirm')).toHaveLength(left));
    await vi.waitFor(() => expect(document.activeElement).toBe(buttons(host, 'Confirm')[0]));
  }
  buttons(host, 'Confirm')[0].click();
  await vi.waitFor(() => expect(document.activeElement).toBe(host.querySelector('#drafts')));
  expect(document.activeElement).not.toBe(host.querySelector('#space'));
  dispose();
});

test('ac3_edit_typed_during_load_of_other_space_does_not_follow', async () => {
  let release: (() => void) | undefined;
  const { host, dispose } = mount(async (name, args) => {
    if (name !== 'api.drafts') return { ok: [] };
    const space = (args as { space: string }).space;
    if (space === 'b') { await new Promise<void>(resolve => { release = resolve; }); return { ok: [draft('b1', 'b')] }; }
    return { ok: [draft('a1')] };
  });
  await vi.waitFor(() => expect(host.querySelector('#value-a1')).not.toBeNull());
  const input = host.querySelector('#space') as HTMLInputElement;
  input.value = 'b'; input.dispatchEvent(new Event('input', { bubbles: true }));
  buttons(host, 'Load space')[0].click();
  await vi.waitFor(() => expect(release).toBeDefined());
  type(host.querySelector('#value-a1') as HTMLTextAreaElement, '2a');
  release!();
  await vi.waitFor(() => expect(host.querySelector('#value-b1')).not.toBeNull());
  expect(host.querySelector('#value-a1')).toBeNull();
  expect(host.textContent).not.toContain('handled elsewhere');
  dispose();
});

test('ac3_edit_typed_after_failed_load_does_not_follow', async () => {
  let failB = true;
  const { host, dispose } = mount(async (name, args) => {
    if (name !== 'api.drafts') return { ok: [] };
    const space = (args as { space: string }).space;
    if (space === 'b') return failB ? { err: 'corrupt_store' } : { ok: [] };
    return { ok: [draft('a1')] };
  });
  await vi.waitFor(() => expect(host.querySelector('#value-a1')).not.toBeNull());
  const input = host.querySelector('#space') as HTMLInputElement;
  input.value = 'b'; input.dispatchEvent(new Event('input', { bubbles: true }));
  buttons(host, 'Load space')[0].click();
  await vi.waitFor(() => expect(host.querySelector('[role=alert]')).not.toBeNull());
  type(host.querySelector('#value-a1') as HTMLTextAreaElement, '2a');
  failB = false;
  buttons(host, 'Load space')[0].click();
  await vi.waitFor(() => expect(host.textContent).toContain('No pending drafts in this space.'));
  expect(host.querySelector('#value-a1')).toBeNull();
  dispose();
});

test('ac4_drop_of_handled_card_clears_it', async () => {
  let pending = [draft('d1')]; let changed: (() => void) | undefined;
  const { host, dispose } = mount(async name => {
    if (name === 'owner.confirm') return { err: 'draft_missing' };
    return name === 'api.drafts' ? { ok: pending } : { ok: [] };
  }, handler => { changed = () => handler({ type: 'changed' }); });
  await vi.waitFor(() => expect(host.querySelector('textarea')).not.toBeNull());
  type(host.querySelector('textarea') as HTMLTextAreaElement, '2a');
  pending = []; changed!();
  await vi.waitFor(() => expect(host.textContent).toContain('handled elsewhere'));
  buttons(host, 'Drop')[0].click();
  await vi.waitFor(() => expect(host.querySelector('textarea')).toBeNull());
  expect(host.textContent).toContain('already handled');
  expect(host.querySelector('[role=alert]')).toBeNull();
  dispose();
});

test.each([[[], true], [[{ attitude: draft('x'), status: 'current' }], false]])('ac5_empty_linked_space_note: history %j', async (rows, noted) => {
  history.replaceState(null, '', '/?space=typo#drafts');
  const histories: unknown[] = [];
  const { host, dispose } = mount(async (name, args) => {
    if (name === 'owner.access') return { ok: [{ identity: 'local/rating', 'declared-reads': ['local/rating#score'], 'declared-writes': ['local/rating#item'], 'approved-reads': [], 'approved-writes': [] }] };
    if (name === 'api.history') { histories.push(args); return { ok: rows }; }
    return { ok: [] };
  });
  await vi.waitFor(() => expect(histories).toHaveLength(1));
  expect(histories[0]).toEqual({ space: 'typo', kinds: ['local/rating#score', 'local/rating#item'], subjects: null });
  await new Promise(resolve => setTimeout(resolve, 10));
  expect(host.textContent?.includes('Space typo has no drafts or attitudes yet')).toBe(noted);
  dispose();
});

test('ac6_draft_header_names_role_and_hides_voice_id', async () => {
  const { host, dispose } = mount(async name => name === 'api.drafts' ? { ok: [draft('d1')] } : { ok: [] });
  await vi.waitFor(() => expect(host.querySelector('textarea')).not.toBeNull());
  const card = host.querySelector('li article') as HTMLElement;
  const details = Array.from(card.querySelectorAll('details')).find(d => d.querySelector('summary')?.textContent === 'Technical details');
  expect(details?.textContent).toContain('agent:local/rating/rater/careful');
  const outside = card.cloneNode(true) as HTMLElement;
  outside.querySelectorAll('details').forEach(d => d.remove());
  expect(outside.textContent).toContain('rater');
  expect(outside.textContent).not.toContain('agent:local/rating/rater/careful');
  dispose();
});
