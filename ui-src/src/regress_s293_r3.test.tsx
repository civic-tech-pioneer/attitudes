/** S293 review r3: role status names the action taken (TECHNICAL 6–7). */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

let dispose: (() => void) | undefined;
afterEach(() => { dispose?.(); dispose = undefined; document.body.replaceChildren(); localStorage.clear(); });

test('regress_s293_role_status_names_action_taken', async () => {
  let enabled = false;
  window.watane = {
    call: async (name, args) => {
      if (name === 'owner.enable-role') { enabled = (args as { enabled: boolean }).enabled; return { ok: null }; }
      if (name === 'api.roles') return { ok: [{ identity: 'local/p', name: 'rater', profile: 'r', worklist: 'local/p#rating.todo', 'item-kind': 'local/p#subject.item', 'output-kind': 'local/p#rating.score', basis: 'assessment', mode: 'stated', enabled }] };
      if (name === 'api.drafts' || name === 'owner.access') return { ok: [] };
      return { ok: null };
    },
    on: () => {},
  };
  const host = document.createElement('div'); document.body.append(host);
  dispose = render(() => <App />, host);
  const button = (text: string) => Array.from(host.querySelectorAll('button')).find(b => b.textContent === text) as HTMLButtonElement | undefined;
  const status = () => host.querySelector('[role="status"]')?.textContent;
  await vi.waitFor(() => expect(button('Enable role')?.disabled).toBe(false));
  button('Enable role')!.click();
  await vi.waitFor(() => expect(button('Disable role')?.disabled).toBe(false));
  expect(status()).toBe('Enabled role rater in default.');
  button('Disable role')!.click();
  await vi.waitFor(() => expect(button('Enable role')?.disabled).toBe(false));
  expect(status()).toBe('Disabled role rater in default.');
});
