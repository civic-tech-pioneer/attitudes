/** S661 round-2 adversary probe, owned by design/TECHNICAL.md section 10. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

afterEach(() => { document.body.replaceChildren(); history.replaceState(null, '', '/'); localStorage.clear(); });
const K1 = 'k1k1k1k1k1k1k1k1k1k1k1k1k1k1k1k1k1k1k1k1k1k1k1k1k1k1';
const K2 = 'q2w4e6r8t0y2u4i6o8p0a2s4d6f8g0h2j4k6l8z0x2c4v6b0n1m3b5v7';
const access = (identity: string, reads: string[], writes: string[] = []) => ({ identity, 'declared-reads': reads, 'declared-writes': writes, 'approved-reads': [], 'approved-writes': [] });

test('adv_S661_double_click_after_change_approves_unread_kinds', async () => {
  const mod = `${K2}/probe`;
  let rows = [access(mod, [`${mod}#probe.one`])];
  let changed = () => {};
  const approvals: { reads: string[] }[] = [];
  window.watane = { call: async (name: string, args: unknown) => {
    if (name === 'owner.access') return { ok: rows };
    if (name === 'owner.self-identity') return { ok: `${K1}/attitudes` };
    if (name === 'owner.approve') { approvals.push(args as { reads: string[] }); return { ok: null }; }
    return { ok: [] };
  }, on: (handler: (event: { type: string }) => void) => { changed = () => handler({ type: 'changed' }); } } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const button = () => host.querySelector(`[data-focus="access:${mod}:approve-all"]`) as HTMLButtonElement;
  await vi.waitFor(() => expect(button()).not.toBeNull());
  rows = [access(mod, [`${mod}#probe.one`, `${K1}/attitudes#attitude.secret`])];
  changed();
  await vi.waitFor(() => expect(host.textContent).toContain('This request changed'));
  button().dispatchEvent(new MouseEvent('click', { bubbles: true, detail: 1 }));
  button().dispatchEvent(new MouseEvent('click', { bubbles: true, detail: 2 }));
  button().dispatchEvent(new MouseEvent('dblclick', { bubbles: true, detail: 2 }));
  await new Promise(resolve => setTimeout(resolve, 50));
  expect(approvals).toEqual([]);
  dispose();
});

test('adv_S661_held_enter_after_change_cannot_approve_unread_kinds', async () => {
  const mod = `${K2}/probe`;
  let rows = [access(mod, [`${mod}#probe.one`])];
  let changed = () => {};
  const approvals: unknown[] = [];
  window.watane = { call: async (name: string, args: unknown) => {
    if (name === 'owner.access') return { ok: rows };
    if (name === 'owner.self-identity') return { ok: `${K1}/attitudes` };
    if (name === 'owner.approve') { approvals.push(args); return { ok: null }; }
    return { ok: [] };
  }, on: (handler: (event: { type: string }) => void) => { changed = () => handler({ type: 'changed' }); } } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const button = () => host.querySelector(`[data-focus="access:${mod}:approve-all"]`) as HTMLButtonElement;
  await vi.waitFor(() => expect(button()).not.toBeNull());
  rows = [access(mod, [`${mod}#probe.one`, `${K1}/attitudes#attitude.secret`])];
  changed();
  await vi.waitFor(() => expect(host.textContent).toContain('This request changed'));
  button().focus();
  for (let repeat = 0; repeat < 3; repeat++) {
    button().dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, repeat: repeat > 0 }));
    button().dispatchEvent(new MouseEvent('click', { bubbles: true, detail: 0 }));
  }
  expect(approvals).toEqual([]);
  dispose();
});
