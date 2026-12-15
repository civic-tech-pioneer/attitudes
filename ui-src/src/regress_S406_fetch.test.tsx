/** S406-3: joining fetches once, and a fetch watane refuses for lack of the followed-read grant shows each member with that reason (F-SHR-5, F-SHR-7; design/TECHNICAL.md 8.4, 8.5). */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import SharedSpaces from './SharedSpaces';

afterEach(() => { document.body.replaceChildren(); vi.restoreAllMocks(); });
const space = 'shared:alice.00112233445566778899aabbccddeeff';
const info = (members: unknown[]) => ({ space, title: 'Q1 backlog', convener: 'alice', joined: true, members });
const alice = { key: 'alice', convener: true, 'this-home': false, state: 'shared', seq: 1, seen: 1, reason: null };
const bob = { key: 'bob', convener: false, 'this-home': false, state: 'missing', reason: null };
const cleo = { key: 'cleo', convener: false, 'this-home': true, state: 'shared', seq: 1, seen: 1, reason: null };

test('s406_ac1_f_shr_5_join_then_fetch_once', async () => {
  const calls: { name: string; args: unknown }[] = [];
  let joined = false;
  window.watane = { call: async (name, args = {}) => {
    calls.push({ name, args });
    if (name === 'owner.join') { joined = true; return { ok: space }; }
    if (name === 'sharing.spaces') return { ok: joined ? [space] : [] };
    if (name === 'sharing.members') return { ok: info([alice]) };
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await new Promise(resolve => setTimeout(resolve, 50));
  const input = host.querySelector('#shared-invite') as HTMLInputElement;
  input.value = space; input.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(button => button.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Joined Q1 backlog'));
  const after = calls.slice(calls.findIndex(call => call.name === 'owner.join'));
  expect(after.filter(call => call.name === 'sharing.refresh').map(call => call.args)).toEqual([{ space }]);
  dispose();
});

test('s406_ac2_f_shr_7_not_granted_shows_each_other_member_with_reason', async () => {
  window.watane = { call: async name => {
    if (name === 'sharing.refresh') return { err: 'not_granted' };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: info([alice, bob, cleo]) };
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('Read public files from web locations you explicitly followed'));
  const rows = Array.from(host.querySelectorAll('article li')).map(row => row.textContent ?? '');
  expect(rows[0]).toMatch(/^● alice: silent, batch 1.*explicitly followed/);
  expect(rows[1]).toMatch(/^● bob: missing: Fetching needs the permission/);
  expect(rows[2]).toMatch(/^● cleo: shared, batch 1/);
  expect(rows[2]).not.toContain('permission');
  expect(host.querySelector('[role=status]')).toBeNull();
  dispose();
});

test('s406_ac2_fetch_now_after_grant_given_clears_the_reason', async () => {
  let granted = false;
  window.watane = { call: async name => {
    if (name === 'sharing.refresh') return granted ? { ok: info([alice, bob]) } : { err: 'not_granted' };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: info([alice, bob]) };
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('Fetching needs the permission'));
  granted = true;
  (Array.from(host.querySelectorAll('button')).find(button => button.textContent === 'Fetch now') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.textContent).toContain('Fetched members’ newest batches.'));
  expect(host.querySelector('article')?.textContent).not.toContain('Fetching needs the permission');
  dispose();
});
