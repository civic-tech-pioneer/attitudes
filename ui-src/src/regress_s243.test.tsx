/** Review regression for owner demo replay, owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { expect, test } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

test('regress_S243_owner_page_marks_demo_space_and_replays_cassette', async () => {
  window.watane = { call: async (name) => name === 'api.roles'
      ? { ok: [{ identity: 'local/aggregate-probe', name: 'rater', profile: 'fixture-rater', worklist: 'w', 'item-kind': 'i', 'output-kind': 'o', basis: 'assessment', mode: 'stated', enabled: false }] }
      : (name === 'api.drafts' || name === 'owner.access') ? { ok: [] } : { ok: null }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  render(() => <App />, host); await new Promise(r => setTimeout(r, 50));
  const labels = Array.from(host.querySelectorAll('button, input, label')).map(n => n.textContent ?? '').join(' | ');
  expect(labels).toMatch(/demo/i); expect(labels).toMatch(/replay/i);
});
