/** S387 owner-page worklist guidance (S394 polish, #104 P1.1, P1.2), owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

afterEach(() => { document.body.replaceChildren(); localStorage.clear(); });

const OLD_LINE = 'Enter an item ID from a listed role';

const mount = () => {
  let enabled = false;
  window.watane = { call: async name => {
    if (name === 'api.roles') return { ok: [{ identity: 'local/rater', name: 'rater', profile: 'fixture', worklist: 'local/rater#rating.todo', 'item-kind': 'local/rater#subject.item', 'output-kind': 'local/rater#rating.score', basis: 'assessment', mode: 'stated', enabled }] };
    if (name === 'owner.enable-role') { enabled = true; return { ok: null }; }
    if (name === 'api.drafts' || name === 'owner.access' || name === 'api.claims') return { ok: [] };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const guidance = () => host.querySelector('.kit-worklist > h2 + p')?.textContent ?? '';
  const type = (value: string) => { const input = host.querySelector('#demo-item') as HTMLInputElement; input.value = value; input.dispatchEvent(new Event('input', { bubbles: true })); };
  return { host, dispose, guidance, type };
};

// The validator's test from the S387 r1 review (#103 P1.1).
test('ac1_F_WRK_2_owner_page_explains_missing_matching_role', async () => {
  const { host, dispose, guidance, type } = mount();
  await vi.waitFor(() => expect(host.textContent).toContain('rater'));
  expect(guidance()).toBe('');
  type('local/rater#subject.item:1');
  await vi.waitFor(() => expect(guidance()).toContain('Enable a matching role'));
  (Array.from(host.querySelectorAll('button')).find(b => b.textContent === 'Enable role') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('.kit-worklist button')?.textContent).toBe('Take item'));
  expect(guidance()).toBe('');
  dispose();
});

test('ac2_F_WRK_2_old_line_hides_while_the_hint_shows', async () => {
  const { host, dispose, guidance, type } = mount();
  await vi.waitFor(() => expect(host.textContent).toContain('rater'));
  expect(host.textContent).toContain(OLD_LINE);
  type('local/rater#subject.item:1');
  await vi.waitFor(() => expect(guidance()).toContain('Enable a matching role'));
  expect(host.textContent).not.toContain(OLD_LINE);
  dispose();
});

test('ac3_F_WRK_2_no_hint_for_a_kind_no_listed_role_has', async () => {
  const { host, dispose, guidance, type } = mount();
  await vi.waitFor(() => expect(host.textContent).toContain('rater'));
  type('local/nope#subject.item:zzz');
  await vi.waitFor(() => expect((host.querySelector('#demo-item') as HTMLInputElement).value).toBe('local/nope#subject.item:zzz'));
  await new Promise(resolve => setTimeout(resolve, 20));
  expect(guidance()).toBe('');
  expect(host.textContent).toContain(OLD_LINE);
  dispose();
});
