/** S293 review: a host changed event must retain demo status and focus (TECHNICAL 6–7). */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

let dispose: (() => void) | undefined;
afterEach(() => { dispose?.(); dispose = undefined; document.body.replaceChildren(); localStorage.clear(); });

let disabledAgain = false;
async function markDemoWithHostEvent(delay = 0, watch = false) {
  disabledAgain = false;
  let handler: (event: { type: string }) => void = () => {};
  window.watane = {
    call: async (name) => {
      if (name === 'owner.demo-space') setTimeout(() => handler({ type: 'changed' }), delay);
      if (name === 'api.drafts' || name === 'owner.access' || name === 'api.roles') return { ok: [] };
      return { ok: null };
    },
    on: (h) => { handler = h; },
  };
  const host = document.createElement('div'); document.body.append(host);
  dispose = render(() => <App />, host);
  const button = (text: string) => Array.from(host.querySelectorAll('button')).find(b => b.textContent === text) as HTMLButtonElement;
  await vi.waitFor(() => expect(button('Mark as demo').disabled).toBe(false));
  button('Mark as demo').focus();
  button('Mark as demo').click();
  await vi.waitFor(() => expect(button('Unmark demo')?.disabled).toBe(false));
  if (watch) { const watched = button('Unmark demo'); new MutationObserver(records => { if (records.some(r => r.target === watched && r.attributeName === 'disabled')) disabledAgain = true; }).observe(watched, { attributes: true }); }
  await new Promise(resolve => setTimeout(resolve, delay + 100));
  return { host, button };
}

test('regress_s293_mark_demo_status_survives_changed_event', async () => {
  const { host } = await markDemoWithHostEvent();
  expect(host.querySelector('[role="status"]')?.textContent).toBe('Marked default as a demo.');
});

test('regress_s293_mark_demo_button_not_disabled_by_changed_event', async () => {
  await markDemoWithHostEvent(200, true);
  expect(disabledAgain).toBe(false);
});

test('regress_s293_role_focus_survives_changed_during_busy', async () => {
  let handler: (event: { type: string }) => void = () => {};
  let enabled = false; let slowNext = false;
  window.watane = {
    call: async (name) => {
      if (name === 'owner.enable-role') {
        enabled = !enabled;
        const sink = document.createElement('input'); document.body.append(sink); sink.focus(); sink.remove();
        slowNext = true;
        handler({ type: 'changed' });
        return { ok: null };
      }
      if (name === 'api.drafts') { if (slowNext) { slowNext = false; await new Promise(r => setTimeout(r, 100)); } return { ok: [] }; }
      if (name === 'owner.access') return { ok: [] };
      if (name === 'api.roles') return { ok: [{ identity: 'local/p', name: 'rater', profile: 'r', worklist: 'local/p#rating.todo', 'item-kind': 'local/p#subject.item', 'output-kind': 'local/p#rating.score', basis: 'assessment', mode: 'stated', enabled }] };
      return { ok: null };
    },
    on: (h) => { handler = h; },
  };
  const host = document.createElement('div'); document.body.append(host);
  dispose = render(() => <App />, host);
  const button = (text: string) => Array.from(host.querySelectorAll('button')).find(b => b.textContent === text) as HTMLButtonElement | undefined;
  await vi.waitFor(() => expect(button('Enable role')?.disabled).toBe(false));
  button('Enable role')!.focus(); button('Enable role')!.click();
  await vi.waitFor(() => expect(button('Disable role')?.disabled).toBe(false));
  await new Promise(r => setTimeout(r, 300));
  expect(document.activeElement?.textContent).toBe('Disable role');
});
