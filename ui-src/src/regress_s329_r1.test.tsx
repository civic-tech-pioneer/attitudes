/** S329 round 1: a missing linked attitude reports its absence in view, owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

afterEach(() => { document.body.replaceChildren(); vi.restoreAllMocks(); history.replaceState(null, '', '/'); });

test('regress_S329_missing_target_note_in_view', async () => {
  history.replaceState(null, '', '?space=default&subject=s%3A9&kind=rating%23score');
  const scrolled: Element[] = [];
  Element.prototype.scrollIntoView = function (this: Element) { scrolled.push(this); };
  window.watane = { call: async name => {
    if (name === 'api.drafts' || name === 'api.roles') return { ok: [] };
    if (name === 'owner.access') return { ok: [{ identity: 'rating', 'declared-reads': ['rating#score'], 'declared-writes': [], 'approved-reads': ['rating#score'], 'approved-writes': [] }] };
    if (name === 'api.current') return { ok: [{ id: 'a:1', space: 'default', subject: 's:9', kind: 'rating#other', author: 'self', voice: 'self', basis: 'opinion', value: [1], seq: 1, state: 'stated', prov: { capability: 'rating', source: 'test' } }] };
    if (name === 'api.get') return { ok: { title: 'Same subject, other kind' } };
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('That attitude was not found or has been retracted.'));
  const note = Array.from(host.querySelectorAll('[role="status"]')).find(node => node.textContent?.includes('not found'));
  await vi.waitFor(() => expect(scrolled.some(element => element === note || element.contains(note!))).toBe(true));
  expect(host.querySelector('.linked-attitude')).toBeNull();
  dispose();
});
