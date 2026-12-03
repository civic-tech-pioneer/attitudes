/** S304 owner draft and linked-space regressions, owned by TECHNICAL 6–7. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

const draft = (value: number[]) => ({ id: 'd1', space: 'target', subject: 's:1', kind: 'score', value, basis: 'opinion', author: 'self', voice: 'agent:rater', prov: { capability: 'rater', source: 'test' } });
afterEach(() => { document.body.replaceChildren(); history.replaceState(null, '', '/'); });

test('regress_s304_live_update_keeps_scroll', async () => {
  history.replaceState(null, '', '/?space=default#drafts');
  const scrolled = vi.fn(); Element.prototype.scrollIntoView = scrolled;
  let changed: (() => void) | undefined;
  window.watane = { call: async name => name === 'api.drafts' ? { ok: [draft([8])] } : { ok: [] }, on: handler => { changed = () => handler({ type: 'changed' }); } };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(scrolled).toHaveBeenCalledTimes(1));
  changed!();
  await new Promise(resolve => setTimeout(resolve, 50));
  expect(scrolled).toHaveBeenCalledTimes(1);
  dispose();
});

test('regress_s304_failing_linked_default_reports_once', async () => {
  history.replaceState(null, '', '/?space=default#drafts');
  let loads = 0;
  window.watane = { call: () => { loads++; return loads > 200 ? new Promise(() => {}) : Promise.resolve({ err: 'invalid_space' }); }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await new Promise(resolve => setTimeout(resolve, 50));
  dispose();
  expect(loads).toBeLessThan(5);
});
test('regress_s304_reloading_linked_space_reports_its_error', async () => {
  history.replaceState(null, '', '/?space=target');
  let fail = false; const spaces: string[] = [];
  window.watane = { call: async (name, args) => { if (name === 'api.drafts') { spaces.push((args as { space: string }).space); if (fail) return { err: 'invalid_space' }; } return { ok: [] }; }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(spaces).toEqual(['target']));
  fail = true;
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Load space') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('[role=alert]')?.textContent).toBe('Enter a valid space name.'));
  expect(spaces).toEqual(['target', 'target']);
  dispose();
});

test('ac1_confirm_keeps_shown_bytes_after_unrelated_change', async () => {
  let changed: (() => void) | undefined;
  let stored = draft([8]);
  let extra = false;
  let confirmed: unknown;
  window.watane = { call: async (name, args) => {
    if (name === 'api.drafts') return { ok: extra ? [stored, { ...draft([3]), id: 'd2' }] : [stored] };
    if (name === 'owner.confirm') { confirmed = args; return { ok: null }; }
    return { ok: [] };
  }, on: handler => { changed = () => handler({ type: 'changed' }); } };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('textarea')).not.toBeNull());
  const value = host.querySelector('textarea') as HTMLTextAreaElement;
  value.value = '2a'; value.dispatchEvent(new Event('input', { bubbles: true }));
  extra = true; changed!();
  await vi.waitFor(() => expect(value.value).toBe('2a'));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Confirm') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(confirmed).toBeDefined());
  expect(confirmed).toEqual({ space: 'default', decisions: [{ id: 'd1', action: 'confirm', value: [42] }] });
  dispose();
});

test('regress_s304_removed_draft_keeps_edit_in_place_until_reload', async () => {
  let changed: (() => void) | undefined;
  let pending = [{ ...draft([1]), id: 'first' }, draft([8])];
  window.watane = { call: async name => name === 'api.drafts' ? { ok: pending } : { ok: [] }, on: handler => { changed = () => handler({ type: 'changed' }); } };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelectorAll('textarea')).toHaveLength(2));
  const value = host.querySelectorAll('textarea')[0] as HTMLTextAreaElement;
  value.value = '2a'; value.dispatchEvent(new Event('input', { bubbles: true }));
  pending = [draft([8])]; changed!();
  await vi.waitFor(() => expect(host.textContent).toContain('handled elsewhere'));
  expect(host.querySelectorAll('textarea')[0]).toBe(value);
  expect(value.value).toBe('2a');
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Load space') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelectorAll('textarea')).toHaveLength(1));
  expect(host.textContent).not.toContain('handled elsewhere');
  dispose();
});

test.each(['default%E2%80%8B', 'default%00', 'default%E2%80%8E'])('regress_s304_invisible_linked_space_uses_default: %s', async linked => {
  history.replaceState(null, '', `/?space=${linked}#drafts`);
  const spaces: string[] = [];
  window.watane = { call: async (name, args) => { if (name === 'api.drafts') spaces.push((args as { space: string }).space); return { ok: [] }; }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(spaces).toEqual(['default']));
  expect(host.textContent).toContain('Showing default instead');
  dispose();
});

test('ac2 linked space opens its pending drafts', async () => {
  history.replaceState(null, '', '/?space=target#drafts');
  const spaces: string[] = [];
  window.watane = { call: async (name, args) => {
    if (name === 'api.drafts') { spaces.push((args as { space: string }).space); return { ok: [draft([8])] }; }
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(spaces).toContain('target'));
  expect((host.querySelector('#space') as HTMLInputElement).value).toBe('target');
  expect(host.querySelector('#drafts')).not.toBeNull();
  dispose();
});

test('regress_s304_draft_edit_survives_changed_event', async () => {
  let changed: (() => void) | undefined;
  let stored = draft([8]);
  window.watane = { call: async name => name === 'api.drafts' ? { ok: [stored] } : { ok: [] }, on: handler => { changed = () => handler({ type: 'changed' }); } };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('textarea')).not.toBeNull());
  const value = host.querySelector('textarea') as HTMLTextAreaElement;
  value.value = '2a'; value.dispatchEvent(new Event('input', { bubbles: true }));
  stored = draft([9]); changed!();
  await vi.waitFor(() => expect(host.textContent).toContain('changed elsewhere'));
  expect(value.value).toBe('2a');
  expect((Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Confirm') as HTMLButtonElement).disabled).toBe(true);
  dispose();
});

test('ac2 unknown linked space falls back with a note', async () => {
  history.replaceState(null, '', '/?space=missing#drafts');
  const spaces: string[] = [];
  window.watane = { call: async (name, args) => {
    if (name === 'api.drafts') { const space = (args as { space: string }).space; spaces.push(space); return space === 'missing' ? { err: 'invalid_space' } : { ok: [] }; }
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(spaces).toEqual(['missing', 'default']));
  expect(host.textContent).toContain('Showing default instead');
  dispose();
});
