/** Adversary regression: a labelled relay draft names its real role, owned by design/TECHNICAL.md section 10. */
// @vitest-environment jsdom
import { expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

test('adv_S582_labelled_draft_shows_declared_role_not_judge', async () => {
  const draft = { id: 'a:5', space: 'default', subject: 's:1', kind: 'local/delib#score', value: [7], basis: 'assessment',
    author: 'self', voice: 'agent:local/delib/advisor/careful/judge/jev', prov: { capability: 'local/delib', source: 'relay:r1' }, seq: 5, state: 'draft' };
  window.watane = { call: async name => name === 'api.drafts' ? { ok: [draft] } : { ok: [] }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.textContent).toMatch(/Drafted by role/));
  expect(host.textContent).toContain('Drafted by role advisor');
  expect(host.textContent).not.toContain('Drafted by role judge');
  dispose();
});
