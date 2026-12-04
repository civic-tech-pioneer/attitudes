/** S329 round 4: same-subject own attitudes must be distinguishable before Retract, owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

afterEach(() => { document.body.replaceChildren(); vi.restoreAllMocks(); history.replaceState(null, '', '/'); });
const mount = (rows: object[], titles: Record<string, string>) => {
  window.watane = { call: async (name, args) => {
    if (name === 'api.drafts' || name === 'api.roles') return { ok: [] };
    if (name === 'owner.access') return { ok: [{ identity: 'rating', 'declared-reads': ['rating#score', 'rating#flag'], 'declared-writes': [], 'approved-reads': ['rating#score', 'rating#flag'], 'approved-writes': [] }] };
    if (name === 'api.current') return { ok: rows };
    if (name === 'api.get') return { ok: { title: titles[(args as { id: string }).id] } };
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  return { host, dispose: render(() => <App />, host) };
};
const row = (id: string, subject: string, kind: string, value: number[]) => ({ id, space: 'default', subject, kind, author: 'self', voice: 'self', basis: 'opinion', value, seq: 1, state: 'stated', prov: { capability: 'rating', source: 'page' } });
const displayed = (host: HTMLElement) => Array.from(host.querySelectorAll('.attitude-list > li, .attitude-list tbody tr'));

test('F4.2 own rows on one subject read differently and retract names differ', async () => {
  const { host, dispose } = mount([row('a:1', 's:1', 'rating#score', [8]), row('a:2', 's:1', 'rating#flag', [1])], { 's:1': 'Budget' });
  await vi.waitFor(() => expect(displayed(host).length).toBe(2));
  const rows = displayed(host);
  expect(rows[0].textContent).not.toBe(rows[1].textContent);
  expect(rows[0].textContent).toContain('score');
  expect(rows[0].textContent).toContain('Value (bytes) 8');
  expect(rows[0].textContent).toContain('stated');
  const names = rows.map(row => row.querySelector('button[data-focus]')?.getAttribute('aria-label'));
  expect(names[0]).toContain('score');
  expect(names[0]).toContain('Budget');
  expect(names[1]).toContain('flag');
  expect(names[0]).not.toBe(names[1]);
  dispose();
});
