/** S545 red: a join whose refresh and reload both meet corrupt_store still says the join succeeded (design/sharing/TECHNICAL.md 8.4). */
// @vitest-environment jsdom
import { render } from 'solid-js/web';
import { expect, test, vi } from 'vitest';
import SharedSpaces from './SharedSpaces';

test('regress_S545_join_corrupt_store_on_reload_still_says_joined', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  let joined = false;
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: joined ? [space] : [] };
    if (name === 'owner.join') { joined = true; return { ok: space }; }
    // member_info and refresh read the same own_key/convener fields: both fail.
    if (name === 'sharing.refresh' || name === 'sharing.members') return { err: 'corrupt_store' };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await new Promise(resolve => setTimeout(resolve, 300));
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Reload the page and try again.'));
  await new Promise(resolve => setTimeout(resolve, 300));
  expect(host.querySelector('[role=status]')?.textContent).toContain(`Joined ${space}`);
  dispose();
});
