/** Review regression for owner demo replay, owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

test('regress_S243_owner_page_marks_demo_space_and_replays_cassette', async () => {
  window.watane = { call: async (name) => name === 'api.roles'
      ? { ok: [{ identity: 'local/aggregate-probe', name: 'rater', profile: 'fixture-rater', worklist: 'w', 'item-kind': 'i', 'output-kind': 'o', basis: 'assessment', mode: 'stated', enabled: false }] }
      : (name === 'api.drafts' || name === 'owner.access') ? { ok: [] } : { ok: null }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('#demo-item')).not.toBeNull());
  const labels = Array.from(host.querySelectorAll('button, input, label')).map(n => n.textContent ?? '').join(' | ');
  expect(labels).toMatch(/demo/i); expect(labels).toMatch(/replay/i);
  dispose();
});

test('f1_1_owner_replays_selected_capability_file_for_loaded_demo_space', async () => {
  document.body.replaceChildren();
  const calls: { name: string; args: unknown }[] = [];
  window.watane = { call: async (name, args) => {
    calls.push({ name, args });
    if (name === 'api.roles') return { ok: [{ identity: 'local/aggregate-probe', name: 'rater', profile: 'fixture-rater', worklist: 'w', 'item-kind': 'local/aggregate-probe#subject.item', 'output-kind': 'o', basis: 'assessment', mode: 'stated', enabled: false }] };
    if (name === 'api.drafts' || name === 'owner.access') return { ok: [] };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const button = (label: string) => Array.from(host.querySelectorAll('button')).find(node => node.textContent === label) as HTMLButtonElement;
  await vi.waitFor(() => expect(button('Mark as demo').disabled).toBe(false));
  expect(button('Replay cassette').disabled).toBe(true);
  button('Mark as demo').click();
  await vi.waitFor(() => expect(button('Unmark demo')).toBeDefined());
  const cassette = { identity: 'local/aggregate-probe', space: 'default', role: 'rater', profile: 'fixture-rater', subject: { kind: 'local/aggregate-probe#subject.item', title: 'Item' }, answer: [41] };
  const input = host.querySelector('#cassette') as HTMLInputElement;
  Object.defineProperty(input, 'files', { configurable: true, value: [{ text: async () => JSON.stringify(cassette) }] });
  input.dispatchEvent(new Event('change', { bubbles: true }));
  const item = host.querySelector('#demo-item') as HTMLInputElement;
  item.value = 'local/aggregate-probe#subject.item:1';
  item.dispatchEvent(new Event('input', { bubbles: true }));
  await vi.waitFor(() => expect(button('Replay cassette').disabled).toBe(false));
  button('Replay cassette').click();
  await vi.waitFor(() => expect(calls.some(call => call.name === 'owner.replay')).toBe(true));
  expect(calls.filter(call => call.name === 'owner.demo-space' || call.name === 'owner.replay')).toEqual([
    { name: 'owner.demo-space', args: { space: 'default', enabled: true } },
    { name: 'owner.replay', args: { space: 'default', identity: 'local/aggregate-probe', name: 'rater', item: 'local/aggregate-probe#subject.item:1', value: [41] } },
  ]);
  dispose();
});
