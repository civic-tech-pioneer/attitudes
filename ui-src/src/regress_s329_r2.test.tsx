/** S329 round 2: Retract keeps focus on the list when the host's `changed` event follows, owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

afterEach(() => { document.body.replaceChildren(); vi.restoreAllMocks(); history.replaceState(null, '', '/'); });

test('regress_S329_retract_focus_survives_changed_event', async () => {
  history.replaceState(null, '', '?space=default');
  Element.prototype.scrollIntoView = function () {};
  const ids = ['a:1', 'a:2', 'a:3'];
  let listener: ((event: { type: string }) => void) | undefined;
  window.watane = { call: async (name, args) => {
    if (name === 'api.drafts' || name === 'api.roles') return { ok: [] };
    if (name === 'owner.access') return { ok: [{ identity: 'rating', 'declared-reads': ['rating#score'], 'declared-writes': [], 'approved-reads': ['rating#score'], 'approved-writes': [] }] };
    if (name === 'api.current') return { ok: ids.map((id, i) => ({ id, space: 'default', subject: `s:${i}`, kind: 'rating#score', author: 'self', voice: 'self', basis: 'opinion', value: [i], seq: i, state: 'stated', prov: { capability: 'rating', source: 'test' } })) };
    if (name === 'api.get') return { ok: { title: `Item ${(args as { id: string }).id}` } };
    if (name === 'owner.retract') {
      ids.splice(ids.indexOf((args as { id: string }).id), 1);
      setTimeout(() => listener?.({ type: 'changed' }), 0);
      return { ok: null };
    }
    return { ok: [] };
  }, on: (handler: (event: { type: string }) => void) => { listener = handler; } } as typeof window.watane;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelectorAll('.attitude-list button[data-focus]').length).toBe(3));
  const first = host.querySelector<HTMLButtonElement>('.attitude-list button[data-focus]')!;
  first.focus();
  first.click();
  await vi.waitFor(() => expect(host.querySelectorAll('.attitude-list li').length).toBe(2));
  await new Promise(resolve => setTimeout(resolve, 200));
  expect(document.activeElement).not.toBe(document.body);
  expect(host.contains(document.activeElement)).toBe(true);
  dispose();
});
