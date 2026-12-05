/** S397 user-sim: a refused batch file shows its 8.4 check reason in plain words (F-SHR-7, F-SHR-10; design/TECHNICAL.md 8.4). */
// @vitest-environment jsdom
import { afterEach, expect, test } from 'vitest';
import { render } from 'solid-js/web';
import SharedSpaces from './SharedSpaces';
afterEach(() => { document.body.replaceChildren(); });
const space = 'shared:alice.00112233445566778899aabbccddeeff';
const info = { space, title: 'Q1 backlog', convener: 'alice', asker: 'local/attitudes', joined: true,
  members: [{ key: 'alice', convener: true, 'this-home': false, state: 'shared', seq: 1, seen: 1, reason: null }] };
for (const code of ['form', 'asker_mismatch', 'foreign_space', 'wrong_author', 'not_member', 'roster_shrunk']) {
  test(`regress_S397_check_reason_plain_words_${code}`, async () => {
    window.watane = { call: async name => name === 'owner.offer' ? { err: code }
      : { ok: name === 'sharing.spaces' ? [space] : name === 'sharing.members' || name === 'sharing.refresh' ? info : [] }, on: () => {} };
    const host = document.createElement('div'); document.body.append(host);
    const dispose = render(() => <SharedSpaces />, host);
    await new Promise(resolve => setTimeout(resolve, 50));
    const input = host.querySelector('input[type=file]') as HTMLInputElement;
    const file = { name: 'altered.batch', arrayBuffer: async () => new Uint8Array([1, 2, 3]).buffer };
    Object.defineProperty(input, 'files', { value: [file] });
    input.dispatchEvent(new Event('change', { bubbles: true }));
    await new Promise(resolve => setTimeout(resolve, 20));
    (Array.from(host.querySelectorAll('button')).find(button => button.textContent === 'Check file') as HTMLButtonElement).click();
    await new Promise(resolve => setTimeout(resolve, 50));
    const status = host.querySelector('[role=status]')?.textContent ?? '';
    expect(status).not.toBe('');
    expect(status).not.toBe(code.replaceAll('_', ' '));
    dispose();
  });
}
