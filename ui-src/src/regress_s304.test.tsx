/** S304 owner draft and linked-space regressions, owned by TECHNICAL 6–7. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

const draft = (value: number[]) => ({ id: 'd1', space: 'target', subject: 's:1', kind: 'score', value, basis: 'opinion', author: 'self', voice: 'agent:rater', prov: { capability: 'rater', source: 'test' } });
afterEach(() => { document.body.replaceChildren(); history.replaceState(null, '', '/'); });

test('regress_s304_linked_drafts_scroll_survives_open_changed', async () => {
  history.replaceState(null, '', '/?space=target#drafts');
  const scrolled = vi.fn(); Element.prototype.scrollIntoView = scrolled;
  window.watane = { call: async name => { await new Promise(r => setTimeout(r, 5)); return name === 'api.drafts' ? { ok: [draft([8])] } : { ok: [] }; },
    on: handler => { setTimeout(() => handler({ type: 'changed' }), 1); } };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await new Promise(r => setTimeout(r, 200));
  expect(scrolled).toHaveBeenCalledTimes(1);
  dispose();
});

test('regress_s304_action_focus_survives_changed_event', async () => {
  const focus = HTMLElement.prototype.focus; const focused: boolean[] = [];
  HTMLElement.prototype.focus = function (this: HTMLElement) { focused.push(!(this as HTMLButtonElement).disabled); focus.call(this); };
  let changed: (() => void) | undefined; let enabled = false; let fired = false;
  window.watane = { call: async name => {
    if (name === 'api.roles') return { ok: [{ identity: 'a', name: 'rater', profile: 'p', worklist: 'w', 'item-kind': 'k', 'output-kind': 'o', basis: 'opinion', mode: 'stated', enabled }] };
    if (name === 'owner.enable-role') { enabled = true; return { ok: null }; }
    if (name === 'api.drafts' && enabled) { if (!fired) { fired = true; changed!(); } else await new Promise(r => setTimeout(r, 20)); }
    return { ok: [] };
  }, on: handler => { changed = () => handler({ type: 'changed' }); } };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Enable role')?.disabled).toBe(false));
  const button = Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Enable role') as HTMLButtonElement;
  focused.length = 0; button.click();
  await new Promise(r => setTimeout(r, 80));
  expect(button.textContent).toBe('Disable role');
  expect(focused).toEqual([true]);
  HTMLElement.prototype.focus = focus; dispose();
});

test('regress_s304_missing_linked_space_with_changed_event_still_falls_back', async () => {
  const later = <T,>(v: T, ms: number) => new Promise<T>(r => setTimeout(() => r(v), ms));
  history.replaceState(null, '', '/?space=missing#drafts');
  const spaces: string[] = []; let changed: (() => void) | undefined;
  window.watane = { call: async (name, args) => { if (name === 'api.drafts') { const s = (args as { space: string }).space; spaces.push(s); return later(s === 'missing' ? { err: 'invalid_space' } : { ok: [] }, 20); } return { ok: [] }; }, on: h => { changed = () => h({ type: 'changed' }); } };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  setTimeout(() => changed!(), 5);
  await new Promise(r => setTimeout(r, 150));
  expect(spaces).toContain('default');
  expect(host.textContent).toContain('Showing default instead');
  dispose();
});

test('regress_s304_failing_linked_default_has_no_fallback_note', async () => {
  history.replaceState(null, '', '/?space=default#drafts');
  let loads = 0;
  window.watane = { call: async name => { if (name === 'api.drafts') loads++; return { err: 'invalid_space' }; }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('[role=alert]')).not.toBeNull());
  await new Promise(resolve => setTimeout(resolve, 20));
  expect(loads).toBe(1);
  expect(host.textContent).not.toContain('Showing default instead');
  dispose();
});
test.each(['missing', 'default%E2%80%8B'])('regress_s304_linked_fallback_scrolls_to_drafts_once: %s', async linked => {
  history.replaceState(null, '', `/?space=${linked}#drafts`);
  const scrolled = vi.fn(); Element.prototype.scrollIntoView = scrolled;
  window.watane = { call: async (name, args) => name === 'api.drafts' && (args as { space: string }).space === 'missing' ? { err: 'invalid_space' } : { ok: [] }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(scrolled).toHaveBeenCalledTimes(1));
  dispose();
});
const button = (host: HTMLElement, text: string) => Array.from(host.querySelectorAll('button')).find(b => b.textContent === text) as HTMLButtonElement;
test('regress_s304_confirmed_edit_leaves_no_handled_card', async () => {
  let pending = [draft([8])];
  window.watane = { call: async name => { if (name === 'owner.confirm') { pending = []; return { ok: null }; } return name === 'api.drafts' ? { ok: pending } : name === 'owner.draft-dates' ? { ok: [{ id: 'd1', 'drafted-at': null, 'replaces-self': false }] } : { ok: [] }; }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('textarea')).not.toBeNull());
  const value = host.querySelector('textarea') as HTMLTextAreaElement;
  value.value = '2a'; value.dispatchEvent(new Event('input', { bubbles: true }));
  button(host, 'Confirm').click();
  await vi.waitFor(() => expect(host.textContent).toContain('Draft confirmed.'));
  expect(host.querySelector('textarea')).toBeNull();
  expect(host.textContent).not.toContain('handled elsewhere');
  dispose();
});
test('regress_s304_flagged_edit_can_still_be_dropped', async () => {
  let changed: (() => void) | undefined; let stored = draft([8]); let dropped: unknown;
  window.watane = { call: async (name, args) => { if (name === 'owner.confirm') { dropped = args; return { ok: null }; } return name === 'api.drafts' ? { ok: [stored] } : { ok: [] }; }, on: handler => { changed = () => handler({ type: 'changed' }); } };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('textarea')).not.toBeNull());
  const value = host.querySelector('textarea') as HTMLTextAreaElement;
  value.value = '2a'; value.dispatchEvent(new Event('input', { bubbles: true }));
  stored = draft([9]); changed!();
  await vi.waitFor(() => expect(host.textContent).toContain('changed elsewhere'));
  button(host, 'Drop').click();
  await vi.waitFor(() => expect(dropped).toEqual({ space: 'default', decisions: [{ id: 'd1', action: 'drop', value: null }] }));
  dispose();
});
test('regress_s304_edit_does_not_follow_into_other_space', async () => {
  window.watane = { call: async (name, args) => name !== 'api.drafts' ? { ok: [] } : { ok: (args as { space: string }).space === 'default' ? [draft([8])] : [] }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('textarea')).not.toBeNull());
  const value = host.querySelector('textarea') as HTMLTextAreaElement;
  value.value = '2a'; value.dispatchEvent(new Event('input', { bubbles: true }));
  const input = host.querySelector('#space') as HTMLInputElement;
  input.value = 'other'; input.dispatchEvent(new Event('input', { bubbles: true }));
  button(host, 'Load space').click();
  await vi.waitFor(() => expect(host.textContent).toContain('No pending drafts in this space.'));
  expect(host.querySelector('textarea')).toBeNull();
  dispose();
});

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

test('F-AGT-2_ac1_confirm_keeps_shown_bytes_after_unrelated_change', async () => {
  let changed: (() => void) | undefined;
  let stored = draft([8]);
  let extra = false;
  let confirmed: unknown;
  window.watane = { call: async (name, args) => {
    if (name === 'api.drafts') return { ok: extra ? [stored, { ...draft([3]), id: 'd2' }] : [stored] };
    if (name === 'owner.draft-dates') return { ok: ['d1', 'd2'].map(id => ({ id, 'drafted-at': null, 'replaces-self': false })) };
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

test('F-SHW-2_ac2 linked space opens its pending drafts', async () => {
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
