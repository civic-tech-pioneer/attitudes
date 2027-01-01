/** S661 owner review regressions, owned by design/store/TECHNICAL.md sections 6–7. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';
import { AuthorVoice } from './kit';

afterEach(() => { document.body.replaceChildren(); history.replaceState(null, '', '/'); localStorage.clear(); });
const access = (identity: string, reads: string[], writes: string[] = []) => ({ identity, 'declared-reads': reads, 'declared-writes': writes, 'approved-reads': [], 'approved-writes': [] });

test('s661_ac1_F_SAF_1_shows_all_requested_kinds_and_refuses_changed_request', async () => {
  let rows = [access('local/ranking', ['local/ranking#ranking.prior', 'local/rating#rating.cell'], ['local/ranking#ranking.prefer'])];
  let changed = () => {};
  const approvals: unknown[] = [];
  window.watane = { call: async (name, args) => {
    if (name === 'api.drafts' || name === 'api.roles' || name === 'api.claims') return { ok: [] };
    if (name === 'owner.access') return { ok: rows };
    if (name === 'owner.self-state-access') return { ok: [] };
    if (name === 'owner.approve') { approvals.push(args); return { ok: null }; }
    return { ok: [] };
  }, on: handler => { changed = () => handler({ type: 'changed' }); } } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('[data-focus="access:local/ranking:approve-all"]')).not.toBeNull());
  expect(host.textContent).toContain('prior');
  expect(host.textContent).toContain('cell');
  expect(host.textContent).toContain('prefer');
  rows = [access('local/ranking', ['local/ranking#ranking.prior', 'local/rating#rating.cell', 'local/rating#rating.new'], ['local/ranking#ranking.prefer'])];
  changed();
  await vi.waitFor(() => expect(host.textContent).toContain('new'));
  (host.querySelector('[data-focus="access:local/ranking:approve-all"]') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(approvals).toHaveLength(1));
  expect(approvals[0]).toMatchObject({ reads: ['local/ranking#ranking.prior', 'local/rating#rating.cell', 'local/rating#rating.new'] });
  dispose();
});

test('s661_ac2_F_SAF_1_link_focuses_known_mod_action', async () => {
  history.replaceState(null, '', '/?space=default&mod=local%2Frating');
  window.watane = { call: async name => name === 'owner.access' ? { ok: [access('local/rating', [], ['local/rating#rating.score'])] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(document.activeElement?.getAttribute('data-focus')).toBe('access:local/rating:approve-all'));
  dispose();
});

test('s661_ac3_F_AGT_2_edit_survives_change_events_before_and_after_action_reply', async () => {
  let changed = () => {};
  const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: 'local/rating#rating.score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating/for:local/triage', prov: { capability: 'local/rating', source: 'test' }, seq: 1, state: 'draft' };
  window.watane = { call: async name => name === 'api.drafts' ? { ok: [draft] } : name === 'api.get' ? { ok: { title: 'Bridge' } } : { ok: [] }, on: handler => { changed = () => handler({ type: 'changed' }); } } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('#draft-list textarea')).not.toBeNull());
  const edit = host.querySelector('#draft-list textarea') as HTMLTextAreaElement;
  edit.value = '2a'; edit.dispatchEvent(new Event('input', { bubbles: true }));
  changed(); changed();
  await vi.waitFor(() => expect((host.querySelector('#draft-list textarea') as HTMLTextAreaElement).value).toBe('2a'));
  expect(host.textContent).toContain('Bridge');
  dispose();
});

test('s661_ac1_F_SHW_7_compact_voice_keeps_full_identity_one_click_away', () => {
  const host = document.createElement('div'); document.body.append(host);
  const voice = 'agent:abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwx/rating/for:qrstuvwxyzabcdefghijklmnopqrstuvwxyzabcdefghijklmn/triage';
  const dispose = render(() => <AuthorVoice author="Rating" voice={voice} />, host);
  expect(host.querySelector('.kit-voice')?.textContent).toContain('for Triage');
  expect(host.querySelector('.kit-voice small')?.textContent).not.toContain(voice);
  const detail = host.querySelector('details');
  expect(detail?.textContent).toContain(voice);
  dispose();
});
