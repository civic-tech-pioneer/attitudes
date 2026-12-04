/** S329 round 3: the owner list keeps the kit attitude table and scopes Retract, owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

afterEach(() => { document.body.replaceChildren(); vi.restoreAllMocks(); history.replaceState(null, '', '/'); });

test('D3.1 retains State and History columns and retracts only own rows', async () => {
  window.watane = { call: async name => {
    if (name === 'api.drafts' || name === 'api.roles') return { ok: [] };
    if (name === 'owner.access') return { ok: [{ identity: 'rating', 'declared-reads': ['rating#score'], 'declared-writes': [], 'approved-reads': ['rating#score'], 'approved-writes': [] }] };
    if (name === 'api.current') return { ok: ['self', 'other'].map((author, i) => ({ id: `a:${i + 1}`, space: 'default', subject: `s:${i}`, kind: 'rating#score', author, voice: 'self', basis: 'opinion', value: [i], seq: i + 1, state: 'stated', prov: { capability: 'rating', source: 'test' } })) };
    if (name === 'api.get') return { ok: { title: 'A subject' } };
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelectorAll('.space-view > .kit-table-scroll tbody tr').length).toBe(2));
  const table = host.querySelector('.space-view > .kit-table-scroll')!;
  expect(Array.from(table.querySelectorAll('thead th')).map(cell => cell.textContent?.trim())).toEqual([
    'Subject', expect.stringContaining('Author and voice'), 'Basis', 'State', 'Provenance', 'History', 'Action',
  ]);
  expect(table.querySelector('caption')?.textContent).toBe('Attitudes');
  expect(table.querySelector('th[aria-sort] .kit-sort')).not.toBeNull();
  const rows = table.querySelectorAll('tbody tr');
  expect((rows[0] as HTMLTableRowElement).cells[3].textContent).toBe('stated');
  expect((rows[0] as HTMLTableRowElement).cells[5].textContent).toBe('—');
  expect(rows[0].querySelectorAll('button[data-focus]').length).toBe(1);
  expect(rows[1].querySelectorAll('button[data-focus]').length).toBe(0);
  dispose();
});
