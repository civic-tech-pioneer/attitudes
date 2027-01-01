/** Red tests from the S290 review: owner page feedback and ids (design/TECHNICAL.md section 7). */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';
const access = [{ identity: 'local/rater', 'declared-reads': ['local/rater#rating.score'], 'declared-writes': ['local/rater#rating.score'], 'approved-reads': ['local/rater#rating.score'], 'approved-writes': [] }];
const role = { identity: 'local/rater', name: 'judge', profile: 'p', worklist: 'local/rater#rating.todo', 'item-kind': 'local/rater#subject.item', 'output-kind': 'local/rater#rating.score', basis: 'assessment', mode: 'stated', enabled: false };
const button = (label: string) => Array.from(document.querySelectorAll('button')).find(node => node.textContent === label) as HTMLButtonElement;
const draft = { id: 'a:1', space: 'default', subject: 'local/rater#subject.item:5', kind: 'local/rater#rating.score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rater', prov: { capability: 'local/rater', source: 'probe' } };
function mount(call: (name: string) => unknown) {
  window.watane = { call: async name => name === 'owner.draft-dates' ? { ok: [{ id: draft.id, 'drafted-at': null, 'replaces-self': false }] } : call(name) as never, on: () => {} };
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
  await vi.waitFor(() => expect(host.textContent).toContain('Approved access for “Rater” (A build of your own · your build) in default.'));
  const input = host.querySelector('#space') as HTMLInputElement;
  input.value = 'other'; input.dispatchEvent(new Event('input', { bubbles: true }));
  button('Load space').click();
  await vi.waitFor(() => expect(button('Approve selected')?.disabled).toBe(false));
  expect(host.textContent).not.toContain('Approved access for “Rater” (A build of your own · your build) in default.');
  dispose();
});

test('regress_S290_roles_failure_still_allows_draft_actions', async () => {
  const { host, dispose } = mount(name => name === 'api.drafts' ? { ok: [draft] } : name === 'owner.access' ? { ok: access } : name === 'api.roles' ? { err: 'not_granted' } : { ok: [] });
  await vi.waitFor(() => expect(host.querySelector('li article')).not.toBeNull());
  expect(button('Confirm').disabled).toBe(false);
  expect(button('Approve selected').disabled).toBe(false);
  dispose();
});

test('regress_S290_withdraw_reports_its_result', async () => {
  const { host, dispose } = mount(name => name === 'owner.access' ? { ok: access } : { ok: [] });
  await vi.waitFor(() => expect(button('Withdraw access')?.disabled).toBe(false));
  button('Withdraw access').click();
  await vi.waitFor(() => expect(host.textContent).toContain('Withdrew access for “Rater” (A build of your own · your build) in default.'));
  dispose();
});

test('regress_S290_demo_mark_survives_reload_and_can_be_unmarked', async () => {
  const calls: unknown[] = [];
  window.watane = { call: async (name, args) => {
    if (name === 'owner.demo-space') calls.push(args);
    if (name === 'api.drafts' || name === 'owner.access' || name === 'api.roles') return { ok: [] };
    return { ok: null };
  }, on: () => {} };
  const first = document.createElement('div'); document.body.append(first);
  const disposeFirst = render(() => <App />, first);
  await vi.waitFor(() => expect(button('Mark as demo')?.disabled).toBe(false));
  button('Mark as demo').click();
  await vi.waitFor(() => expect(button('Unmark demo')).toBeDefined());
  disposeFirst(); first.remove();
  const second = document.createElement('div'); document.body.append(second);
  const disposeSecond = render(() => <App />, second);
  await vi.waitFor(() => expect(button('Unmark demo')).toBeDefined());
  const input = second.querySelector('#space') as HTMLInputElement;
  input.value = 'other'; input.dispatchEvent(new Event('input', { bubbles: true }));
  button('Load space').click();
  await vi.waitFor(() => expect(button('Mark as demo')).toBeDefined());
  input.value = 'default'; input.dispatchEvent(new Event('input', { bubbles: true }));
  button('Load space').click();
  await vi.waitFor(() => expect(button('Unmark demo')).toBeDefined());
  button('Unmark demo').click();
  await vi.waitFor(() => expect(button('Mark as demo')).toBeDefined());
  expect(calls).toEqual([{ space: 'default', enabled: true }, { space: 'default', enabled: false }]);
  disposeSecond();
});

test.each([
  ['not_demo_space', /Mark this space as a demo/],
  ['unexpected_code', /unexpected code/],
])('regress_S290_error_%s_is_readable', async (code, message) => {
  const { host, dispose } = mount(name => name === 'owner.enable-role' ? { err: code } : name === 'api.roles' ? { ok: [role] } : name === 'owner.access' ? { ok: access } : { ok: [] });
  await vi.waitFor(() => expect(button('Enable role')?.disabled).toBe(false));
  button('Enable role').click();
  await vi.waitFor(() => expect(host.querySelector('[role="alert"]')?.textContent).toMatch(message));
  dispose();
});

test('regress_S290_space_name_is_trimmed_for_calls', async () => {
  const spaces: string[] = [];
  window.watane = { call: async (name, args) => { if (name === 'api.drafts') spaces.push((args as { space: string }).space); return { ok: [] }; }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(button('Load space')).toBeDefined());
  const input = host.querySelector('#space') as HTMLInputElement;
  input.value = ' b '; input.dispatchEvent(new Event('input', { bubbles: true }));
  button('Load space').click();
  await vi.waitFor(() => expect(spaces).toContain('b'));
  expect(spaces).not.toContain(' b ');
  dispose();
});

test('regress_S290_foreign_role_kind_keeps_its_owner', async () => {
  const foreign = { ...role, 'item-kind': 'local/other#subject.item' };
  const { host, dispose } = mount(name => name === 'api.roles' ? { ok: [foreign] } : name === 'owner.access' ? { ok: access } : { ok: [] });
  await vi.waitFor(() => expect(host.textContent).toContain('local/other#subject.item'));
  dispose();
});

test('ac1_roles_returned_error_is_reported_without_locking_actions', async () => {
  const { host, dispose } = mount(name => name === 'api.drafts' ? { ok: [draft] } : name === 'owner.access' ? { ok: access } : name === 'api.roles' ? { err: 'corrupt_store' } : { ok: [] });
  await vi.waitFor(() => expect(button('Confirm')?.disabled).toBe(false));
  expect(host.textContent).toMatch(/roles could not be loaded/i);
  expect(button('Approve selected').disabled).toBe(false);
  dispose();
});

test('ac1_roles_thrown_error_is_reported_without_locking_actions', async () => {
  const { host, dispose } = mount(name => { if (name === 'api.roles') throw Error('internal'); return name === 'api.drafts' ? { ok: [draft] } : name === 'owner.access' ? { ok: access } : { ok: [] }; });
  await vi.waitFor(() => expect(button('Confirm')?.disabled).toBe(false));
  expect(host.textContent).toMatch(/roles could not be loaded/i);
  dispose();
});

test('ac4_load_trim_updates_field_and_actions', async () => {
  const { host, dispose } = mount(name => name === 'owner.access' ? { ok: access } : { ok: [] });
  await vi.waitFor(() => expect(button('Approve selected')?.disabled).toBe(false));
  const input = host.querySelector('#space') as HTMLInputElement;
  input.value = ' b '; input.dispatchEvent(new Event('input', { bubbles: true }));
  button('Load space').click();
  await vi.waitFor(() => expect(button('Approve selected').disabled).toBe(false));
  expect(input.value).toBe('b');
  dispose();
});

test('ac4_error_clears_earlier_approval_status', async () => {
  const { host, dispose } = mount(name => name === 'owner.access' ? { ok: access } : name === 'api.roles' ? { ok: [role] } : name === 'owner.enable-role' ? { err: 'not_granted' } : { ok: [] });
  await vi.waitFor(() => expect(button('Approve selected')?.disabled).toBe(false));
  button('Approve selected').click();
  await vi.waitFor(() => expect(host.textContent).toContain('Approved access'));
  button('Enable role').click();
  await vi.waitFor(() => expect(host.querySelector('[role="alert"]')).not.toBeNull());
  expect(host.textContent).not.toContain('Approved access for local/rater');
  dispose();
});

test('ac4_space_input_clears_demo_mark_before_reload', async () => {
  const { host, dispose } = mount(name => name === 'owner.access' ? { ok: access } : { ok: [] });
  await vi.waitFor(() => expect(button('Mark as demo')?.disabled).toBe(false));
  button('Mark as demo').click();
  await vi.waitFor(() => expect(button('Unmark demo')).toBeDefined());
  const input = host.querySelector('#space') as HTMLInputElement;
  input.value = 'other'; input.dispatchEvent(new Event('input', { bubbles: true }));
  expect(button('Mark as demo')).toBeDefined();
  dispose();
});

test('ac3_role_and_demo_actions_report_success_and_restore_focus', async () => {
  let enabled = false;
  const { host, dispose } = mount(name => {
    if (name === 'owner.enable-role') enabled = true;
    return name === 'owner.access' ? { ok: access } : name === 'api.roles' ? { ok: [{ ...role, enabled }] } : { ok: [] };
  });
  await vi.waitFor(() => expect(button('Enable role')?.disabled).toBe(false));
  const enable = button('Enable role'); enable.focus(); enable.click();
  await vi.waitFor(() => expect(host.textContent).toContain('Enabled role judge in default.'));
  expect(document.activeElement).toBe(enable);
  const mark = button('Mark as demo'); mark.focus(); mark.click();
  await vi.waitFor(() => expect(host.textContent).toContain('Marked default as a demo.'));
  expect(document.activeElement).toBe(mark);
  dispose();
});

test('ac3_withdraw_refusal_does_not_ask_for_approval', async () => {
  const { host, dispose } = mount(name => name === 'owner.access' ? { ok: access } : name === 'owner.withdraw' ? { err: 'not_granted' } : { ok: [] });
  await vi.waitFor(() => expect(button('Withdraw access')?.disabled).toBe(false));
  button('Withdraw access').click();
  await vi.waitFor(() => expect(host.querySelector('[role="alert"]')).not.toBeNull());
  expect(host.querySelector('[role="alert"]')?.textContent).toContain('Withdrawal was refused');
  expect(host.querySelector('[role="alert"]')?.textContent).not.toContain('Approve');
  dispose();
});

test('focus_stays_on_role_button_after_toggle', async () => {
  let enabled = false;
  const { dispose } = mount(name => {
    if (name === 'owner.enable-role') { enabled = !enabled; document.body.tabIndex = -1; document.body.focus(); }
    return name === 'owner.access' ? { ok: access } : name === 'api.roles' ? { ok: [{ ...role, enabled }] } : { ok: [] };
  });
  await vi.waitFor(() => expect(button('Enable role')?.disabled).toBe(false));
  const enable = button('Enable role'); enable.focus(); enable.click();
  await vi.waitFor(() => expect(button('Disable role')).toBeDefined());
  await Promise.resolve();
  expect(document.activeElement?.textContent).toBe('Disable role');
  dispose();
});

test('roles_error_clears_after_successful_reload', async () => {
  let fail = true;
  const { host, dispose } = mount(name => name === 'api.roles' ? (fail ? { err: 'corrupt_store' } : { ok: [role] }) : name === 'owner.access' ? { ok: access } : { ok: [] });
  await vi.waitFor(() => expect(host.textContent).toMatch(/roles could not be loaded/i));
  fail = false; button('Load space').click();
  await vi.waitFor(() => expect(button('Enable role')).toBeDefined());
  expect(host.textContent).not.toMatch(/roles could not be loaded/i);
  dispose();
});

test('focus_stays_on_access_button_after_approval_refresh', async () => {
  const { dispose } = mount(name => {
    if (name === 'owner.approve') { document.body.tabIndex = -1; document.body.focus(); }
    return name === 'owner.access' ? { ok: access } : { ok: [] };
  });
  await vi.waitFor(() => expect(button('Approve selected')?.disabled).toBe(false));
  button('Approve selected').click();
  await vi.waitFor(() => expect(button('Approve selected')?.disabled).toBe(false));
  await vi.waitFor(() => expect(document.activeElement?.textContent).toBe('Approve selected'));
  dispose();
});

test('mark_demo_restores_focus_when_browser_blurs_disabled_button', async () => {
  const { host, dispose } = mount(name => { if (name === 'owner.demo-space') { document.body.tabIndex = -1; document.body.focus(); } return name === 'owner.access' ? { ok: access } : { ok: [] }; });
  await vi.waitFor(() => expect(button('Mark as demo')?.disabled).toBe(false));
  const mark = button('Mark as demo'); mark.focus(); mark.click();
  await vi.waitFor(() => expect(host.textContent).toContain('Marked default as a demo.'));
  await vi.waitFor(() => expect(document.activeElement).toBe(mark));
  dispose();
});

test('approve_selected_requires_at_least_one_checked_kind', async () => {
  const emptySelection = [{ ...access[0], 'approved-reads': [] }];
  const { host, dispose } = mount(name => name === 'owner.access' ? { ok: emptySelection } : { ok: [] });
  await vi.waitFor(() => expect(host.querySelector('input[type="checkbox"]')).not.toBeNull());
  expect(button('Approve selected').disabled).toBe(true);
  const checkbox = host.querySelector('input[type="checkbox"]') as HTMLInputElement;
  checkbox.click();
  expect(button('Approve selected').disabled).toBe(false);
  dispose();
});

test('disable_role_reports_its_result', async () => {
  let enabled = true;
  const { host, dispose } = mount(name => {
    if (name === 'owner.enable-role') enabled = false;
    return name === 'api.roles' ? { ok: [{ ...role, enabled }] } : name === 'owner.access' ? { ok: access } : { ok: [] };
  });
  await vi.waitFor(() => expect(button('Disable role')?.disabled).toBe(false));
  button('Disable role').click();
  await vi.waitFor(() => expect(host.textContent).toContain('Disabled role judge in default.'));
  dispose();
});

test('unmark_demo_reports_plain_result', async () => {
  const { host, dispose } = mount(name => name === 'owner.access' ? { ok: access } : { ok: [] });
  await vi.waitFor(() => expect(button('Mark as demo')?.disabled).toBe(false));
  button('Mark as demo').click();
  await vi.waitFor(() => expect(button('Unmark demo')?.disabled).toBe(false));
  button('Unmark demo').click();
  await vi.waitFor(() => expect(host.textContent).toContain('default is no longer a demo.'));
  dispose();
});
