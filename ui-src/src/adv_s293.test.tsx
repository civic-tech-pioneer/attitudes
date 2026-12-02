/** S293 adversary: changed events must not steal owner focus (TECHNICAL 10). */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

const role = (name: string, enabled: boolean) => ({ identity: 'evil', name, profile: 'p', worklist: 'evil#w', 'item-kind': 'evil#i', 'output-kind': 'evil#o', basis: 'opinion', mode: 'stated', enabled });
const draft = { id: 'a:9', space: 'default', subject: 's:1', kind: 'evil#o', value: [1], basis: 'opinion', author: 'evil', voice: 'agent:evil/r/p', prov: { capability: 'evil', source: 'x' } };
let dispose: (() => void) | undefined;
afterEach(() => { dispose?.(); dispose = undefined; document.body.replaceChildren(); localStorage.clear(); });

async function setup() {
  let handler: (event: { type: string }) => void = () => {};
  let release: (() => void) | null = null;
  let hold = false;
  window.watane = {
    call: async (name) => {
      if (name === 'api.roles') {
        if (hold) await new Promise<void>(resolve => { release = resolve; });
        return { ok: [role('disabled-one', false), role('other', true)] };
      }
      if (name === 'api.drafts') return { ok: [{ ...draft }] };
      return { ok: [] };
    },
    on: (h) => { handler = h; },
  };
  const host = document.createElement('div'); document.body.append(host);
  dispose = render(() => <App />, host);
  const button = (text: string) => Array.from(host.querySelectorAll('button')).find(b => b.textContent === text) as HTMLButtonElement;
  await vi.waitFor(() => expect(button('Enable role')?.disabled).toBe(false));
  return { host, button, fire: () => { hold = true; handler({ type: 'changed' }); }, release: () => { hold = false; release?.(); } };
}

test('adv_s293_changed_event_steals_focus_to_other_role_button', async () => {
  const { button, fire, release } = await setup();
  button('Enable role').focus(); fire();
  await new Promise(r => setTimeout(r, 10));
  button('Disable role').focus(); release();
  await new Promise(r => setTimeout(r, 10));
  expect(document.activeElement?.textContent).toBe('Disable role');
});

test('adv_s293_changed_event_steals_focus_from_draft_value_typing', async () => {
  const { host, button, fire, release } = await setup();
  button('Enable role').focus(); fire();
  await new Promise(r => setTimeout(r, 10));
  const textarea = host.querySelector('textarea') as HTMLTextAreaElement;
  textarea.focus(); release();
  await new Promise(r => setTimeout(r, 10));
  expect(document.activeElement).toBe(textarea);
});

test('changed_event_keeps_focus_on_remaining_draft_button', async () => {
  const { button, fire, release } = await setup();
  button('Drop').focus(); fire();
  await new Promise(r => setTimeout(r, 10)); release();
  await new Promise(r => setTimeout(r, 50));
  expect(document.activeElement?.textContent).toBe('Drop');
});
