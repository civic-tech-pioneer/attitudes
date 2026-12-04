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

test('D2.1 focuses the next displayed retract after sorting and filtering, and keeps focus on failure', async () => {
  history.replaceState(null, '', '?space=default');
  const rows = [
    { id: 'a:1', voice: 'self' },
    { id: 'a:2', voice: 'agent:z' },
    { id: 'a:3', voice: 'agent:a' },
  ];
  let rejectNext = false;
  let listener: ((event: { type: string }) => void) | undefined;
  window.watane = { call: async (name, args) => {
    if (name === 'api.drafts' || name === 'api.roles') return { ok: [] };
    if (name === 'owner.access') return { ok: [{ identity: 'rating', 'declared-reads': ['rating#score'], 'declared-writes': [], 'approved-reads': ['rating#score'], 'approved-writes': [] }] };
    if (name === 'api.current') return { ok: rows.map((row, i) => ({ ...row, space: 'default', subject: `s:${i}`, kind: 'rating#score', author: 'self', basis: 'opinion', value: [i], seq: i, state: 'stated', prov: { capability: 'rating', source: 'test' } })) };
    if (name === 'api.get') return { ok: { title: (args as { id: string }).id } };
    if (name === 'owner.retract') {
      if (rejectNext) { rejectNext = false; return { err: 'attitude_missing' }; }
      rows.splice(rows.findIndex(row => row.id === (args as { id: string }).id), 1);
      setTimeout(() => listener?.({ type: 'changed' }), 0);
      return { ok: null };
    }
    return { ok: [] };
  }, on: handler => { listener = handler; } } as typeof window.watane;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const controls = () => Array.from(host.querySelectorAll<HTMLButtonElement>('.attitude-list button[data-focus]'));
  await vi.waitFor(() => expect(controls().length).toBe(3));
  (Array.from(host.querySelectorAll('button')).find(button => button.textContent?.startsWith('Sort by author')) as HTMLButtonElement).click();
  expect(controls().map(button => button.dataset.focus)).toEqual(['retract:a:3', 'retract:a:2', 'retract:a:1']);
  const survivor = controls()[1];
  controls()[0].focus();
  controls()[0].click();
  await vi.waitFor(() => expect(controls().length).toBe(2));
  await new Promise(resolve => setTimeout(resolve, 50));
  expect(controls()[0]).toBe(survivor);
  expect(document.activeElement).toBe(survivor);

  rejectNext = true;
  survivor.click();
  await vi.waitFor(() => expect(host.querySelector('[role="alert"]')?.textContent).toContain('That attitude is no longer current'));
  expect(document.activeElement).toBe(survivor);
  expect(controls().length).toBe(2);

  const voices = host.querySelector('select[aria-label="Voices"]') as HTMLSelectElement;
  voices.value = 'people'; voices.dispatchEvent(new Event('change', { bubbles: true }));
  expect(controls().map(button => button.dataset.focus)).toEqual(['retract:a:1']);
  controls()[0].focus(); controls()[0].click();
  await vi.waitFor(() => expect(controls().length).toBe(0));
  await vi.waitFor(() => expect(document.activeElement).toBe(host.querySelector('#attitudes-title')));
  dispose();
});
