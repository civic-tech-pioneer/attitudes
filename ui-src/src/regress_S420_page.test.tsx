/** S420 user-sim: the owner page says a sentence for each sharing state and names the watane app (design/TECHNICAL.md 6, 8.4, 8.8). */
// @vitest-environment jsdom
import { afterEach, expect, test } from 'vitest';
import { render } from 'solid-js/web';
import SharedSpaces from './SharedSpaces';
afterEach(() => { document.body.replaceChildren(); });
const space = 'shared:alice.00112233445566778899aabbccddeeff';
const wait = (ms = 50) => new Promise(resolve => setTimeout(resolve, ms));
const member = (extra: object) => ({ key: 'alice', convener: false, 'this-home': false, state: 'shared', seq: 1, seen: 1, reason: null, ...extra });
const mount = async (errs: Record<string, string>, members: object[] = [member({})]) => {
  window.watane = { call: async name => name in errs ? { err: errs[name] }
    : { ok: name === 'sharing.spaces' ? [space] : name === 'sharing.members' || name === 'sharing.refresh' ? { space, title: 'Q1', convener: 'alice', joined: true, members } : name === 'owner.followed' ? [] : [] }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  render(() => <SharedSpaces />, host);
  await wait();
  return host;
};
const button = (host: HTMLElement, text: string) => Array.from(host.querySelectorAll('button')).find(b => b.textContent?.startsWith(text)) as HTMLButtonElement;
const status = (host: HTMLElement) => host.querySelector('[role=status]')?.textContent ?? '';
const check = async (host: HTMLElement) => {
  const input = host.querySelector('input[type=file]') as HTMLInputElement;
  Object.defineProperty(input, 'files', { value: [{ name: 'b', arrayBuffer: async () => new Uint8Array([1]).buffer }], configurable: true });
  input.dispatchEvent(new Event('change', { bubbles: true }));
  await wait(20);
  button(host, 'Check file').click();
  await wait();
};

test('ac1_refused_share_is_a_sentence', async () => {
  const host = await mount({ 'sharing.share': 'refused' });
  button(host, 'Share').click(); await wait();
  expect(status(host)).toMatch(/refused/); expect(status(host)).not.toBe('refused'); expect(status(host).split(' ').length).toBeGreaterThan(4);
});
test('ac2_too_large_to_accept_on_offer_and_row_but_share_on_own_share', async () => {
  let host = await mount({ 'owner.offer': 'batch_too_large' });
  await check(host);
  expect(status(host)).toContain('too large to accept');
  host.remove(); document.body.replaceChildren();
  host = await mount({}, [member({ state: 'silent', reason: 'batch_too_large' })]);
  expect(host.textContent).toContain('too large to accept');
  host.remove(); document.body.replaceChildren();
  host = await mount({ 'sharing.share': 'batch_too_large' });
  button(host, 'Share').click(); await wait();
  expect(status(host)).toContain('too large to share');
});
test('ac3_roster_shrunk', async () => {
  const host = await mount({ 'owner.offer': 'roster_shrunk' });
  await check(host);
  expect(status(host)).toContain('older or leaves out an earlier member');
});
test('ac4_bad_signature_names_the_member', async () => {
  const host = await mount({ 'owner.offer': 'bad_signature' });
  await check(host);
  expect(status(host)).toContain('not signed by the member it names');
});
test('ac5_input_cleared_after_check', async () => {
  const host = await mount({});
  const input = host.querySelector('input[type=file]') as HTMLInputElement;
  let value = 'C:\\fakepath\\b.batch';
  Object.defineProperty(input, 'value', { get: () => value, set: (next: string) => { value = next; }, configurable: true });
  await check(host);
  expect(value).toBe('');
  expect(button(host, 'Check file').disabled).toBe(true);
  await check(host);
  expect(status(host)).toContain('accepted');
});
test('ac6_no_identity_names_the_watane_app', async () => {
  const host = await mount({ 'sharing.share': 'no_identity' });
  button(host, 'Share').click(); await wait();
  expect(status(host)).toMatch(/watane app/); expect(status(host)).toMatch(/preview|without the app/);
});
test('ac7_rows_marked_in_words', async () => {
  const host = await mount({}, [member({ convener: true }), member({ key: 'cleo', 'this-home': true })]);
  const rows = Array.from(host.querySelectorAll('li')).map(li => li.textContent ?? '');
  expect(rows[0]).toContain('(convener)'); expect(rows[1]).toContain('(this home)');
});
