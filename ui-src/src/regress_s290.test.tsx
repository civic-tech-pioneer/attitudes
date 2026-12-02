/** Red tests from the S290 review: owner page feedback and ids (design/TECHNICAL.md section 7). */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';
const access = [{ identity: 'local/rater', 'declared-reads': ['local/rater#rating.score'], 'declared-writes': ['local/rater#rating.score'], 'approved-reads': [], 'approved-writes': [] }];
const role = { identity: 'local/rater', name: 'judge', profile: 'p', worklist: 'local/rater#rating.todo', 'item-kind': 'local/rater#subject.item', 'output-kind': 'local/rater#rating.score', basis: 'assessment', mode: 'stated', enabled: false };
const button = (label: string) => Array.from(document.querySelectorAll('button')).find(node => node.textContent === label) as HTMLButtonElement;
const draft = { id: 'a:1', space: 'default', subject: 'local/rater#subject.item:5', kind: 'local/rater#rating.score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rater', prov: { capability: 'local/rater', source: 'probe' } };
function mount(call: (name: string) => unknown) {
  window.watane = { call: async name => call(name) as never, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  return { host, dispose: render(() => <App />, host) };
}
afterEach(() => { document.body.replaceChildren(); localStorage.clear(); });

test('regress_S290_draft_subject_id_shown_once', async () => {
  const { host, dispose } = mount(name => name === 'api.drafts' ? { ok: [draft] } : name === 'owner.access' ? { ok: access } : { ok: [] });
  await vi.waitFor(() => expect(host.querySelector('li article')).not.toBeNull());
  expect((host.querySelector('li article')?.textContent ?? '').split(draft.subject).length - 1).toBe(1);
  dispose();
});

test('regress_S290_enable_role_refusal_does_not_claim_withdrawal', async () => {
  const { host, dispose } = mount(name => name === 'owner.enable-role' ? { err: 'not_granted' } : name === 'api.roles' ? { ok: [role] } : name === 'owner.access' ? { ok: access } : { ok: [] });
  await vi.waitFor(() => expect(button('Enable role')?.disabled).toBe(false));
  button('Enable role').click();
  await vi.waitFor(() => expect(host.querySelector('[role="alert"]')).not.toBeNull());
  expect(host.querySelector('[role="alert"]')?.textContent).not.toMatch(/withdrawn/i);
  dispose();
});

test('regress_S290_access_feedback_cleared_when_another_space_loads', async () => {
  const { host, dispose } = mount(name => name === 'owner.access' ? { ok: access } : { ok: [] });
  await vi.waitFor(() => expect(button('Approve selected')?.disabled).toBe(false));
  button('Approve selected').click();
  await vi.waitFor(() => expect(host.textContent).toContain('Approved access for local/rater in default.'));
  const input = host.querySelector('#space') as HTMLInputElement;
  input.value = 'other'; input.dispatchEvent(new Event('input', { bubbles: true }));
  button('Load space').click();
  await vi.waitFor(() => expect(button('Approve selected')?.disabled).toBe(false));
  expect(host.textContent).not.toContain('Approved access for local/rater in default.');
  dispose();
});

test('regress_S290_roles_failure_still_allows_draft_actions', async () => {
  const { host, dispose } = mount(name => name === 'api.drafts' ? { ok: [draft] } : name === 'owner.access' ? { ok: access } : name === 'api.roles' ? { err: 'not_granted' } : { ok: [] });
  await vi.waitFor(() => expect(host.querySelector('li article')).not.toBeNull());
  expect(button('Confirm').disabled).toBe(false);
  expect(button('Approve selected').disabled).toBe(false);
  dispose();
});
