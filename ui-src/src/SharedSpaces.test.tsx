/** Shared space owner journey checks, owned by design/TECHNICAL.md 8 and 6. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import SharedSpaces from './SharedSpaces';

afterEach(() => { document.body.replaceChildren(); vi.restoreAllMocks(); });

class WataneError extends Error {
  constructor(readonly code: string, message: string) { super(message); this.name = 'WataneError'; }
}
test('regress_s561_convener_finds_invite_after_reload', async () => {
  const space = 'shared:alice.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: 'Q1 backlog', convener: 'alice', joined: true,
      members: [{ key: 'alice', convener: true, 'this-home': true, state: 'shared', seq: 1 }, { key: 'bob', convener: false, 'this-home': false, state: 'missing' }] } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('Q1 backlog'));
  expect(host.textContent).toContain(space); // F-SHR-1
  dispose();
});

test('ac1_F_SAF_3_public_warning_precedes_first_share', async () => {
  window.watane = { call: async name => ({ ok: name === 'owner.followed' ? [{ key: 'bob', compromised: false }] : [] }), on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('bob'));
  expect(host.textContent).toContain('A shared space is public');
  expect(host.textContent).toContain('Make and share');
  dispose();
});

test('ac2_F_SHR_1_create_passes_selected_followed_key_and_nonce', async () => {
  const calls: { name: string; args: unknown }[] = [];
  window.watane = { call: async (name, args) => { calls.push({ name, args }); return { ok: name === 'owner.followed' ? [{ key: 'bob', compromised: false }] : name === 'sharing.spaces' ? [] : 'shared:alice.00112233445566778899aabbccddeeff' }; }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('bob'));
  const title = host.querySelector('#shared-title') as HTMLInputElement;
  title.value = 'Q1 backlog'; title.dispatchEvent(new Event('input', { bubbles: true }));
  (host.querySelector('input[type=checkbox]') as HTMLInputElement).click();
  (Array.from(host.querySelectorAll('button')).find(button => button.textContent === 'Make and share') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(calls.some(call => call.name === 'owner.create-shared')).toBe(true));
  const call = calls.find(call => call.name === 'owner.create-shared')?.args as { title: string; nonce: string; members: string[] };
  expect(call.title).toBe('Q1 backlog'); expect(call.members).toEqual(['bob']); expect(call.nonce).toMatch(/^[a-f0-9]{32}$/);
  dispose();
});

test('f_shr_5_and_7_refresh_on_load_and_show_fetch_result_on_change', async () => {
  const calls: string[] = [];
  let status = 'not_found';
  const space = 'shared:alice.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    calls.push(name);
    if (name === 'owner.followed') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: 'Q1', convener: 'alice', joined: true, members: [{ key: 'bob', convener: false, 'this-home': false, state: 'missing', reason: status }] } };
    if (name === 'owner.access') return { ok: [] };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const { createSignal } = await import('solid-js');
  const [changed, setChanged] = createSignal(0);
  const dispose = render(() => <SharedSpaces changed={changed()} />, host);
  await vi.waitFor(() => expect(calls).toContain('sharing.refresh'));
  status = 'not_eligible'; setChanged(1);
  await vi.waitFor(() => expect(host.textContent).toContain('not through an explicit follow of their channel'));
  dispose();
});

test('write file again publishes the held batch without sharing again', async () => {
  const space = 'shared:alice.00112233445566778899aabbccddeeff';
  const calls: string[] = [];
  window.watane = { call: async name => {
    calls.push(name);
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: 'Q1', convener: 'alice', joined: true, members: [] } };
    if (name === 'owner.publish') return { ok: { seq: 2, written: true } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  const button = await vi.waitFor(() => {
    const found = Array.from(host.querySelectorAll('button')).find(item => item.textContent === 'Write file again');
    expect(found).toBeTruthy(); return found as HTMLButtonElement;
  });
  button.click();
  await vi.waitFor(() => expect(host.textContent).toContain('Wrote batch 2 to the picked folder.'));
  expect(calls).toContain('owner.publish');
  expect(calls).not.toContain('sharing.share');
  dispose();
});

test('preview explains that sharing needs the watane app', async () => {
  window.watane = { call: async name => {
    if (name === 'owner.followed') return { ok: [{ key: 'bob', compromised: false }] };
    if (name === 'sharing.spaces') return { ok: [] };
    if (name === 'owner.create-shared') return { err: 'no_identity' };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('bob'));
  const title = host.querySelector('#shared-title') as HTMLInputElement;
  title.value = 'Q1'; title.dispatchEvent(new Event('input', { bubbles: true }));
  (host.querySelector('input[type=checkbox]') as HTMLInputElement).click();
  (Array.from(host.querySelectorAll('button')).find(button => button.textContent === 'Make and share') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.textContent).toContain('Sharing needs the watane app with your identity'));
  dispose();
});

test.each([
  ['member_not_followed', 'This member is not followed here. Follow their channel, then try again.'],
  ['compromised', 'This member’s key is compromised'],
  ['state_conflict', 'The shared space changed while you were sharing'],
])('s526_ac1_F_SHR_7_explains_%s', async (code, expected) => {
  window.watane = { call: async name => {
    if (name === 'owner.followed') return { ok: [{ key: 'bob', compromised: false }] };
    if (name === 'sharing.spaces') return { ok: [] };
    if (name === 'owner.create-shared') return { err: code };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('bob'));
  const title = host.querySelector('#shared-title') as HTMLInputElement;
  title.value = 'Q1'; title.dispatchEvent(new Event('input', { bubbles: true }));
  (host.querySelector('input[type=checkbox]') as HTMLInputElement).click();
  (Array.from(host.querySelectorAll('button')).find(button => button.textContent === 'Make and share') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.textContent).toContain(expected));
  dispose();
});

test('s526_ac2_F_SHR_7_compromised_member_has_its_own_reason', async () => {
  const space = 'shared:alice.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: 'Q1', convener: 'alice', joined: true,
      members: [{ key: 'bob', convener: false, 'this-home': false, state: 'excluded', reason: 'compromised' }] } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('This member’s key is compromised'));
  expect(host.textContent).not.toContain('This member is no longer followed');
  dispose();
});

test('s526_r1_p1_2_F_SHR_2_join_shows_compromised_convener', async () => {
  window.watane = { call: async name => {
    if (name === 'owner.followed') return { ok: [{ key: 'convener', compromised: true }] };
    if (name === 'sharing.spaces') return { ok: [] };
    if (name === 'owner.join') return { err: 'compromised' };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('#shared-invite')).toBeTruthy());
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = 'shared:convener.00112233445566778899aabbccddeeff';
  invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(button => button.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.textContent).toContain('This member’s key is compromised'));
  expect(host.textContent).not.toContain('no longer followed');
  dispose();
});

test.each([
  ['state_unavailable', 'this home could not save the latest shared state'],
  ['followed_unavailable', 'your watane app could not say whom you follow'],
])('s526_r1_p1_5_F_SHR_7_join_%s_names_fetch_now_once', async (code, cause) => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  let joined = false;
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: joined ? [space] : [] };
    if (name === 'owner.join') { joined = true; return { ok: space }; }
    if (name === 'sharing.refresh') return { err: code };
    if (name === 'sharing.members') return { ok: { space, title: '', convener: 'convener', joined: false, members: [] } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('#shared-invite')).toBeTruthy());
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(button => button.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.textContent).toContain(`Joined this space, but fetching`));
  const status = host.querySelector('[role=status]')?.textContent ?? '';
  expect(status).toContain(cause);
  expect(status).toContain('; use Fetch now on its row to try again.');
  expect(status.match(/Fetch now/g)).toHaveLength(1);
  dispose();
});

test('regress_s529_join_again_explains_space_exists', async () => {
  // #159: pressing Join again after a failed fetch must explain the existing row.
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'owner.join') return { err: 'space_exists' };
    if (name === 'sharing.refresh' || name === 'sharing.members') return { ok: { space, title: '', convener: 'convener', joined: false, members: [] } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('#shared-invite')).toBeTruthy());
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.textContent).toContain('You already joined this space'));
  expect(host.textContent).toContain('use Fetch now on its row');
  expect(host.textContent).not.toContain('space exists');
  dispose();
});

test('s536_ac1_F_SHR_7_join_corrupt_store_has_a_next_step', async () => {
  const code = 'corrupt_store'; const nextStep = 'Reload the page';
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [] };
    if (name === 'owner.join') return { err: code };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('#shared-invite')).toBeTruthy());
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.textContent).toContain(nextStep));
  expect(host.textContent).not.toContain(code.replaceAll('_', ' '));
  dispose();
});

test('s536_r1_F_SHR_7_join_refresh_corrupt_store_has_a_next_step', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  let joined = false;
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: joined ? [space] : [] };
    if (name === 'owner.join') { joined = true; return { ok: space }; }
    if (name === 'sharing.refresh') return { err: 'corrupt_store' };
    if (name === 'sharing.members') return { ok: { space, title: '', convener: 'convener', joined: false, members: [] } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Reload the page and try again.'));
  expect(host.querySelector('[role=status]')?.textContent).toContain(`Joined this space`);
  expect(host.querySelector('[role=status]')?.textContent).not.toContain('use Fetch now');
  dispose();
});

test('s536_r1_F_SHR_7_unavailable_member_reason_ends_with_period', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: '', convener: 'convener', joined: true,
      members: [{ key: 'bob', convener: false, 'this-home': false, state: 'silent', reason: 'unavailable' }] } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('.shared-space li')?.textContent).toContain('try again.'));
  dispose();
});

test('s536_ac3_F_SHR_7_fetch_not_shared_has_a_next_step', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: 'Q1', convener: 'convener', joined: true, members: [] } };
    if (name === 'sharing.refresh') return { err: 'not_shared' };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  const button = await vi.waitFor(() => {
    const found = Array.from(host.querySelectorAll('button')).find(item => item.textContent === 'Fetch now');
    expect(found).toBeTruthy(); return found as HTMLButtonElement;
  });
  button.click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('check the invite'));
  dispose();
});

test('s536_ac2_F_SHR_7_missing_convener_batch_has_file_next_step', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  let joined = false;
  let refreshed = false;
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: joined ? [space] : [] };
    if (name === 'owner.join') { joined = true; return { ok: space }; }
    if (name === 'sharing.refresh') { refreshed = true; return { ok: { space, title: '', convener: 'convener', joined: false, members: [{ key: 'convener', convener: true, 'this-home': false, state: 'missing', reason: 'not_found' }] } }; }
    if (name === 'sharing.members') return refreshed ? { ok: { space, title: '', convener: 'convener', joined: false, members: [] } } : { ok: null };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Ask the convener to write the file, or use Check file'));
  dispose();
});

test.each([
  ['ok', false], ['not_granted', true],
])('s545_ac1_ac3_F_SHR_7_join_%s_reports_completion', async (outcome, denied) => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  let joined = false;
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: joined ? [space] : [] };
    if (name === 'owner.join') { joined = true; return { ok: space }; }
    if (name === 'sharing.refresh') return denied ? { err: 'not_granted' } : { ok: { space, title: 'Q1', convener: 'convener', joined: true, members: [] } };
    if (name === 'sharing.members') return { ok: { space, title: 'Q1', convener: 'convener', joined: true, members: [] } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain(`Joined Q1`));
  const status = host.querySelector('[role=status]')?.textContent ?? '';
  expect(status).not.toContain('Joining ');
  if (denied) {
    expect(status).toContain('Read public files from web locations you explicitly followed');
    expect(status).toContain('use Check file');
  } else expect(status).toBe(`Joined Q1. Checked the convener’s batch; see its row for the result.`);
  dispose();
});

test('s529_member_without_web_address_explains_file_fallback', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: 'Q1', convener: 'convener', joined: true,
      members: [{ key: 'bob', convener: false, 'this-home': false, state: 'missing', reason: 'no_location' }] } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('.shared-space li')?.textContent).toContain('Ask them for a batch file'));
  expect(host.querySelector('.shared-space li')?.textContent).toContain('use Check file');
  dispose();
});

test('s529_roster_shrink_points_to_followed_keys', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: 'Q1', convener: 'convener', joined: true,
      members: [{ key: 'convener', convener: true, 'this-home': false, state: 'silent', reason: 'roster_shrunk' }] } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('.shared-space li')?.textContent).toContain('check the followed keys and use Fetch now'));
  dispose();
});

test('s529_join_without_convener_address_does_not_point_to_an_absent_row', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [] };
    if (name === 'owner.join') return { err: 'no_location' };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('#shared-invite')).toBeTruthy());
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(button => button.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Ask them to add one'));
  expect(host.querySelector('[role=status]')?.textContent).not.toContain('Check file');
  dispose();
});

test('s529_stale_publish_tells_convener_to_sign_new_roster', async () => {
  const space = 'shared:alice.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: 'Q1', convener: 'alice', joined: true, members: [] } };
    if (name === 'owner.publish') return { err: 'compromised' };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  const button = await vi.waitFor(() => {
    const found = Array.from(host.querySelectorAll('button')).find(item => item.textContent === 'Write file again');
    expect(found).toBeTruthy(); return found as HTMLButtonElement;
  });
  button.click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Use Share to sign a new roster'));
  dispose();
});

test('s554_ac1_F_SHR_2_F_SHR_7_bad_invite_has_next_step', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'sharing.spaces') return { ok: [] };
    if (name === 'owner.join') return { err: 'invite_invalid' };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Ask the convener for a new invite'));
  expect(host.querySelector('[role=status]')?.textContent).not.toContain('invite invalid');
  expect(host.querySelector('[role=status]')?.textContent).not.toContain(space);
  dispose();
});

test('s554_ac4_F_SHR_7_first_load_failure_shows_plain_reason', async () => {
  window.watane = { call: async name => name === 'sharing.spaces' ? { err: 'corrupt_store' } : { ok: [] }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Reload the page and try again.'));
  expect(host.querySelector('[role=status]')?.textContent).not.toContain('Error');
  dispose();
});

test('s554_ac4_F_SHR_7_changed_reload_shows_plain_reason', async () => {
  const { createSignal } = await import('solid-js');
  const [changed, setChanged] = createSignal(0);
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  let fail = false;
  window.watane = { call: async name => {
    if (name === 'sharing.spaces') return fail ? { err: 'corrupt_store' } : { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: 'Q1', convener: 'convener', joined: true, members: [] } };
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces changed={changed()} />, host);
  await vi.waitFor(() => expect(host.querySelector('.shared-space h3')?.textContent).toBe('Q1'));
  fail = true; setChanged(1);
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Reload the page and try again.'));
  expect(host.querySelector('[role=status]')?.textContent).not.toContain('Error');
  dispose();
});

test('s554_ac3_F_SHR_7_join_advice_uses_its_own_fetch', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  const row = { space, title: 'Q1', convener: 'convener', joined: true, members: [] };
  let joined = false;
  let refreshes = 0;
  let denyBackground!: (value: { err: string }) => void;
  let resolveTitle!: (value: { ok: typeof row }) => void;
  const background = new Promise<{ err: string }>(resolve => { denyBackground = resolve; });
  const title = new Promise<{ ok: typeof row }>(resolve => { resolveTitle = resolve; });
  let memberReads = 0;
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') { memberReads++; return joined && memberReads === 2 ? title : { ok: row }; }
    if (name === 'owner.join') { joined = true; return { ok: space }; }
    if (name === 'sharing.refresh') return ++refreshes === 1 ? background : { ok: { ...row, title: '' } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(refreshes).toBe(1));
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(memberReads).toBe(2));
  expect(refreshes).toBe(2);
  denyBackground({ err: 'not_granted' });
  resolveTitle({ ok: row });
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Joined Q1. Checked the convener’s batch'));
  expect(host.querySelector('[role=status]')?.textContent).not.toContain('needs the permission');
  dispose();
});

test('s554_ac4_F_SHR_7_background_member_reload_shows_plain_reason', async () => {
  const { createSignal } = await import('solid-js');
  const [changed, setChanged] = createSignal(0);
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  let memberReads = 0;
  let refreshes = 0;
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: 'Q1', convener: 'convener', joined: true,
      members: ++memberReads >= 3 ? [{ key: 'bob', convener: false, 'this-home': false, state: 'missing' }] : [] } };
    if (name === 'sharing.refresh') return ++refreshes === 1 ? { ok: null } : { err: 'corrupt_store' };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces changed={changed()} />, host);
  await vi.waitFor(() => expect(memberReads).toBe(2));
  setChanged(1);
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Reload the page and try again.'));
  expect(host.querySelector('[role=status]')?.textContent).not.toContain('Error');
  dispose();
});

test('s561_ac1_ac2_F_SHR_7_joined_row_hides_invite_and_reuses_refresh_title', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  const row = { space, title: 'Q1', convener: 'convener', joined: true, members: [] };
  let joined = false;
  let memberReads = 0;
  let spaceReads = 0;
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') { spaceReads++; return { ok: joined ? [space] : [] }; }
    if (name === 'owner.join') { joined = true; return { ok: space }; }
    if (name === 'sharing.refresh') return { ok: row };
    if (name === 'sharing.members') { memberReads++; return { ok: row }; }
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(spaceReads).toBe(2));
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('.shared-space h3')?.textContent).toBe('Q1'));
  expect(memberReads).toBe(1);
  expect(host.querySelector('.shared-space')?.textContent).not.toContain(space);
  expect(host.querySelector('[role=status] bdi')?.textContent).toBe('Q1');
  dispose();
});

test('s565_ac3_F_SHR_7_join_ack_survives_first_background_error', async () => {
  const { createSignal } = await import('solid-js');
  const [changed, setChanged] = createSignal(0);
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  const row = { space, title: 'Q1', convener: 'convener', joined: true, members: [] };
  let joined = false;
  let fail = false;
  let reads = 0;
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') { reads++; return fail ? { err: 'corrupt_store' } : { ok: joined ? [space] : [] }; }
    if (name === 'owner.join') { joined = true; return { ok: space }; }
    if (name === 'sharing.refresh' || name === 'sharing.members') return { ok: row };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces changed={changed()} />, host);
  await vi.waitFor(() => expect(reads).toBeGreaterThanOrEqual(2));
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Joined Q1'));
  await vi.waitFor(() => expect(reads).toBe(3));
  fail = true; setChanged(1);
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Reload the page and try again'));
  expect(host.querySelector('[role=status]')?.textContent).toContain('Joined Q1');
  expect(reads).toBe(4);
  setChanged(2);
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).not.toContain('Joined Q1'));
  expect(reads).toBe(5);
  dispose();
});

test('s565_ac3_F_SHR_7_successful_background_reload_clears_join_notice', async () => {
  const { createSignal } = await import('solid-js');
  const [changed, setChanged] = createSignal(0);
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  const row = { space, title: 'Q1', convener: 'convener', joined: true, members: [] };
  let joined = false;
  let fail = false;
  let reads = 0;
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') { reads++; return fail ? { err: 'corrupt_store' } : { ok: joined ? [space] : [] }; }
    if (name === 'owner.join') { joined = true; return { ok: space }; }
    if (name === 'sharing.refresh' || name === 'sharing.members') return { ok: row };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces changed={changed()} />, host);
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Joined Q1'));
  const before = reads;
  setChanged(1);
  await vi.waitFor(() => expect(reads).toBeGreaterThan(before));
  await vi.waitFor(() => expect(host.querySelector('.shared-space h3')?.textContent).toBe('Q1'));
  fail = true; setChanged(2);
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Reload the page and try again'));
  expect(host.querySelector('[role=status]')?.textContent).not.toContain('Joined Q1');
  dispose();
});

test('s572_ac3_F_SHR_7_unrelated_typeerror_is_not_network_advice', async () => {
  window.watane = { call: async name => {
    if (name === 'owner.followed') throw new TypeError('Unexpected host response');
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Unexpected host response'));
  expect(host.querySelector('[role=status]')?.textContent).not.toContain('could not reach your watane app');
  dispose();
});

test.each(['Failed to fetch', 'connection'])('s565_ac1_F_SHR_7_%s_gives_connection_next_step', async reason => {
  window.watane = { call: async name => {
    if (name === 'owner.followed') throw reason === 'connection' ? new WataneError('connection', 'The page connection closed') : new Error(reason);
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toMatch(/reload the page/i));
  expect(host.querySelector('[role=status]')?.textContent).not.toBe(reason);
  dispose();
});

test.each(['Load failed', 'NetworkError when attempting to fetch resource.'])('s565_r1_F_SHR_7_%s_typeerror_gives_network_next_step', async message => {
  window.watane = { call: async name => {
    if (name === 'owner.followed') throw new TypeError(message);
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain('Check its connection, then reload the page'));
  expect(host.querySelector('[role=status]')?.textContent).not.toContain(message);
  dispose();
});

test.each(['connection', 'Failed to fetch'])('s572_ac1_F_SHR_7_join_fetch_%s_gives_reload_step', async reason => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  const row = { space, title: 'Q1', convener: 'convener', joined: true, members: [] };
  let joined = false;
  let reads = 0;
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') { reads++; return { ok: joined ? [space] : [] }; }
    if (name === 'owner.join') { joined = true; return { ok: space }; }
    if (name === 'sharing.refresh') throw reason === 'connection' ? new WataneError('connection', 'The page connection closed') : new Error(reason);
    if (name === 'sharing.members') return { ok: row };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(reads).toBeGreaterThanOrEqual(2));
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain(reason === 'connection' ? 'The page lost its connection to your watane app' : 'The page could not reach your watane app'));
  expect(host.querySelector('[role=status]')?.textContent).toMatch(/reload the page and try again\./i);
  dispose();
});

test('s561_r1_p1_5_untitled_row_has_short_identifier', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: '', convener: 'convener', joined: false, members: [] } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('.shared-space h3')?.textContent).toContain('ccddeeff'));
  expect(host.querySelector('.shared-space')?.textContent).not.toContain(space);
  dispose();
});

test('s561_ac3_F_SHR_7_same_tick_denial_does_not_change_join_advice', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  const row = { space, title: 'Q1', convener: 'convener', joined: true, members: [] };
  let joined = false;
  let refreshes = 0;
  let deny!: (value: { err: string }) => void;
  let ok!: (value: { ok: typeof row }) => void;
  const background = new Promise<{ err: string }>(resolve => { deny = resolve; });
  const joining = new Promise<{ ok: typeof row }>(resolve => { ok = resolve; });
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: row };
    if (name === 'owner.join') { joined = true; return { ok: space }; }
    if (name === 'sharing.refresh') return ++refreshes === 1 ? background : joining;
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(refreshes).toBe(1));
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = space; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(refreshes).toBe(2));
  expect(joined).toBe(true);
  ok({ ok: row }); deny({ err: 'not_granted' });
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toMatch(/Checked the convener|needs the permission/));
  expect(host.querySelector('[role=status]')?.textContent).not.toContain('needs the permission');
  dispose();
});

test.each([
  ['member_not_followed', 'Follow their channel'],
  ['owner_only', 'Open it in your watane app'],
  ['not_invited', 'Ask the convener for an invite'],
  ['not_convener', 'Ask the convener'],
])('s561_ac4_F_SHR_7_join_%s_gives_next_step', async (code, advice) => {
  window.watane = { call: async name => name === 'owner.join' ? { err: code } : { ok: [] }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  const invite = host.querySelector('#shared-invite') as HTMLInputElement;
  invite.value = 'invite'; invite.dispatchEvent(new Event('input', { bubbles: true }));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Join') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('[role=status]')?.textContent).toContain(advice));
  dispose();
});

test('s565_ac2_F_SHR_7_unreachable_fetch_has_a_next_step', async () => {
  const space = 'shared:convener.00112233445566778899aabbccddeeff';
  window.watane = { call: async name => {
    if (name === 'owner.followed' || name === 'owner.access') return { ok: [] };
    if (name === 'sharing.spaces') return { ok: [space] };
    if (name === 'sharing.members') return { ok: { space, title: 'Q1', convener: 'convener', joined: true,
      members: [{ key: 'convener', convener: true, 'this-home': false, state: 'missing', reason: 'unreachable' }] } };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <SharedSpaces />, host);
  await vi.waitFor(() => expect(host.querySelector('.shared-space li')?.textContent).toContain('Use Fetch now to try again, or use Check file'));
  expect(host.querySelector('.shared-space')?.textContent).not.toContain(space); // F-SHR-7: member home cannot expose convener invite
  dispose();
});
