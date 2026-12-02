/** S243-2: demo replay rejects mismatched and malformed cassette inputs. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

const kind = 'local/aggregate-probe#subject.item';
const role = { identity: 'local/aggregate-probe', name: 'rater', profile: 'fixture-rater', worklist: 'w', 'item-kind': kind, 'output-kind': 'o', basis: 'assessment', mode: 'stated', enabled: false };
const item = `${kind}:1`;
const cassette = { identity: role.identity, space: 'default', role: role.name, profile: role.profile, subject: { kind, title: 'Item' }, answer: [41] };
let dispose: (() => void) | undefined;
afterEach(() => { dispose?.(); dispose = undefined; document.body.replaceChildren(); localStorage.clear(); });

async function setup() {
  const calls: string[] = [];
  window.watane = { call: async (name) => {
    calls.push(name);
    if (name === 'api.roles') return { ok: [role] };
    if (name === 'api.drafts' || name === 'owner.access') return { ok: [] };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  dispose = render(() => <App />, host);
  const button = (text: string) => Array.from(host.querySelectorAll('button')).find(b => b.textContent === text) as HTMLButtonElement;
  await vi.waitFor(() => expect(button('Mark as demo').disabled).toBe(false));
  button('Mark as demo').click();
  await vi.waitFor(() => expect(button('Unmark demo')).toBeDefined());
  const file = host.querySelector('#cassette') as HTMLInputElement;
  const subject = host.querySelector('#demo-item') as HTMLInputElement;
  const space = host.querySelector('#space') as HTMLInputElement;
  async function replay(value: unknown, subjectId = item) {
    Object.defineProperty(file, 'files', { configurable: true, value: [{ text: async () => JSON.stringify(value) }] });
    file.dispatchEvent(new Event('change', { bubbles: true }));
    subject.value = subjectId; subject.dispatchEvent(new Event('input', { bubbles: true }));
    await vi.waitFor(() => expect(button('Replay cassette').disabled).toBe(false));
    button('Replay cassette').click();
    await vi.waitFor(() => expect(button('Replay cassette').disabled).toBe(false));
  }
  return { calls, host, button, replay, space };
}

test('valid replay reports its item', async () => {
  const { calls, host, replay } = await setup();
  await replay(cassette);
  expect(calls.filter(n => n === 'owner.replay')).toHaveLength(1);
  expect(host.textContent).toContain(`Replayed ${item}.`);
});

test.each([
  ['another space', { ...cassette, space: 'other' }, item],
  ['wrong item kind', cassette, 'other#subject.item:1'],
  ['wrong cassette subject kind', { ...cassette, subject: { kind: 'other#subject.item', title: 'Item' } }, item],
  ['wrong role profile', { ...cassette, profile: 'another-profile' }, item],
  ['oversized answer', { ...cassette, answer: Array(4097).fill(1) }, item],
  ['invalid byte', { ...cassette, answer: [256] }, item],
])('rejects %s', async (_label, value, subjectId) => {
  const { calls, replay } = await setup();
  await replay(value, subjectId);
  expect(calls).not.toContain('owner.replay');
});

test('changing space clears demo mark', async () => {
  const { calls, button, replay, space } = await setup();
  await replay(cassette);
  space.value = 'other'; space.dispatchEvent(new Event('input', { bubbles: true }));
  expect(button('Replay cassette').disabled).toBe(true);
  expect(calls).toContain('owner.replay');
  button('Load space').click();
  await vi.waitFor(() => expect(button('Mark as demo')).toBeDefined());
  expect(button('Replay cassette').disabled).toBe(true);
});

test('space change clears replay status', async () => {
  const { host, replay, space } = await setup();
  await replay(cassette);
  expect(host.textContent).toContain(`Replayed ${item}.`);
  space.value = 'other'; space.dispatchEvent(new Event('input', { bubbles: true }));
  expect(host.textContent).not.toContain('Replayed');
});

test('ac2_unreadable_cassette_error_is_plain', async () => {
  const { host, button } = await setup();
  const file = host.querySelector('#cassette') as HTMLInputElement;
  Object.defineProperty(file, 'files', { configurable: true, value: [{ text: async () => '{not json' }] });
  file.dispatchEvent(new Event('change', { bubbles: true }));
  const subject = host.querySelector('#demo-item') as HTMLInputElement;
  subject.value = item; subject.dispatchEvent(new Event('input', { bubbles: true }));
  await vi.waitFor(() => expect(button('Replay cassette').disabled).toBe(false));
  button('Replay cassette').click();
  await vi.waitFor(() => expect(host.querySelector('[role="alert"]')?.textContent).toContain('This file is not a cassette.'));
  expect(host.querySelector('[role="alert"]')?.textContent).not.toMatch(/JSON|position|property name/);
});

test('failed_replay_restores_focus_to_replay_button', async () => {
  const { host, button } = await setup();
  const file = host.querySelector('#cassette') as HTMLInputElement;
  Object.defineProperty(file, 'files', { configurable: true, value: [{ text: async () => '{not json' }] });
  file.dispatchEvent(new Event('change', { bubbles: true }));
  const subject = host.querySelector('#demo-item') as HTMLInputElement;
  subject.value = item; subject.dispatchEvent(new Event('input', { bubbles: true }));
  await vi.waitFor(() => expect(button('Replay cassette').disabled).toBe(false));
  button('Replay cassette').focus();
  document.body.tabIndex = -1; document.body.focus();
  button('Replay cassette').click();
  await vi.waitFor(() => expect(host.querySelector('[role="alert"]')).not.toBeNull());
  await vi.waitFor(() => expect(document.activeElement).toBe(button('Replay cassette')));
});
