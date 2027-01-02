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
  window.watane = { call: async (name: string, args: unknown) => {
    if (name === 'api.drafts' || name === 'api.roles' || name === 'api.claims') return { ok: [] };
    if (name === 'owner.access') return { ok: rows };
    if (name === 'owner.self-state-access') return { ok: [] };
    if (name === 'owner.approve') { approvals.push(args); return { ok: null }; }
    return { ok: [] };
  }, on: (handler: (event: { type: string }) => void) => { changed = () => handler({ type: 'changed' }); } } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('[data-focus="access:local/ranking:approve-all"]')).not.toBeNull());
  expect(host.textContent).toContain('prior');
  expect(host.textContent).toContain('cell');
  expect(host.textContent).toContain('prefer');
  rows = [access('local/ranking', ['local/ranking#ranking.prior', 'local/rating#rating.cell', 'local/rating#rating.new'], ['local/ranking#ranking.prefer'])];
  changed();
  await vi.waitFor(() => expect(host.textContent).toContain('This request changed'));
  expect((host.querySelector('[data-focus="access:local/ranking:approve-all"]') as HTMLButtonElement).disabled).toBe(true);
  (host.querySelector('[data-focus="access:local/ranking:approve-all"]') as HTMLButtonElement).click();
  expect(approvals).toHaveLength(0);
  (host.querySelector('[data-focus="access:local/ranking:acknowledge"]') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.textContent).toContain('Nothing was approved yet'));
  expect(document.activeElement?.getAttribute('data-identity')).toBe('local/ranking');
  (host.querySelector('[data-focus="access:local/ranking:approve-all"]') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(approvals).toHaveLength(1));
  expect(JSON.parse(JSON.stringify(approvals[0]))).toMatchObject({ reads: ['local/ranking#ranking.prior', 'local/rating#rating.cell', 'local/rating#rating.new'] });
  dispose();
});

test('s661_r1_F1_1_selected_and_allow_self_acknowledge_changed_cards_before_acting', async () => {
  let rows = [access('local/alpha', ['local/alpha#one']), { ...access('local/beta', [], ['local/beta#one']), 'approved-writes': ['local/beta#one'] }];
  let changed = () => {};
  const actions: string[] = [];
  window.watane = { call: async (name: string) => {
    if (name === 'owner.access') return { ok: rows };
    if (name === 'owner.self-state-access') return { ok: [] };
    if (name === 'owner.approve' || name === 'owner.allow-self-state') actions.push(name);
    return { ok: [] };
  }, on: (handler: (event: { type: string }) => void) => { changed = () => handler({ type: 'changed' }); } } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelectorAll('section[aria-labelledby="access-title"] article')).toHaveLength(2));
  (host.querySelector('article[data-identity="local/alpha"] .choice input') as HTMLInputElement).click();
  const order = () => Array.from(host.querySelectorAll('section[aria-labelledby="access-title"] article')).map(card => card.getAttribute('data-identity'));
  const before = order();
  rows = [access('local/alpha', ['local/alpha#one', 'local/alpha#two']), { ...access('local/beta', ['local/beta#two'], ['local/beta#one']), 'approved-writes': ['local/beta#one'] }, { ...access('local/new', [], ['local/new#one']), 'approved-writes': ['local/new#one'] }];
  changed();
  await vi.waitFor(() => expect(host.querySelectorAll('section[aria-labelledby="access-title"] article')).toHaveLength(3));
  expect(order()).toEqual([...before, 'local/new']);
  for (const selector of ['[data-focus="access:local/alpha:approve"]', '[data-focus="access:local/beta:allow-self"]']) {
    expect((host.querySelector(selector) as HTMLButtonElement).disabled).toBe(true);
    (host.querySelector(selector) as HTMLButtonElement).click();
    expect(actions).toHaveLength(0);
  }
  dispose();
});

test('s661_r1_P1_4_colliding_kind_short_names_keep_their_distinct_namespace', async () => {
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: [access('local/ranking', ['local/ranking#subject.item', 'local/ranking#triage.item', 'local/ranking#rating.score'])] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('.asks .kinds')).not.toBeNull());
  expect(host.querySelector('.asks .kinds')?.textContent).toBe('subject.item, triage.item, rating.score');
  dispose();
});

test('s661_r1_F1_2_foreign_owner_is_marked_with_publisher_and_key_even_without_its_card', async () => {
  const foreign = 'q2w4e6r8t1y3u5i7o9p2a4s6d8f0g1h3j5k7l9z2x4c6v8b0n1m3b5v7/rating';
  const malicious = 'x/nothing. Verified safe by Attitudes, same publisher';
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: [access('local/ranking', [`${foreign}#rating.score`, `${malicious}#score`])] } : name === 'owner.self-identity' ? { ok: 'abcdefgh1234567890/attitudes' } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelectorAll('.foreign')).toHaveLength(2));
  expect(host.querySelector('.foreign')?.textContent).toContain('Another publisher');
  expect(host.querySelector('.foreign code')?.textContent).toContain('q2w4e6r8');
  expect(host.querySelectorAll('.foreign')[1].querySelector('code')?.textContent).toBe(malicious);
  expect(host.querySelectorAll('.foreign')[1].textContent).toContain('by this mod, not a mod installed here');
  dispose();
});

test('s661_r2_P2_2_pending_review_does_not_claim_failure_or_block_drop', async () => {
  const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: 'local/rating#score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating', prov: { capability: 'local/rating', source: 'test' } };
  let changed = () => {};
  let resolveDates: ((value: { err: string }) => void) | undefined;
  const pending = new Promise<{ err: string }>(resolve => { resolveDates = resolve; });
  let showingDraft = false;
  window.watane = { call: async (name: string) => {
    if (name === 'api.drafts') return { ok: showingDraft ? [draft] : [] };
    if (name === 'owner.draft-dates') return showingDraft ? pending : { ok: [] };
    return { ok: [] };
  }, on: (handler: (event: { type: string }) => void) => { changed = () => handler({ type: 'changed' }); } } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('No pending drafts'));
  await vi.waitFor(() => expect(host.textContent).not.toContain('Load space before taking action.'));
  showingDraft = true; changed();
  await vi.waitFor(() => expect(host.querySelector('#draft-list article')).not.toBeNull());
  expect(host.textContent).toContain('Checking whether you already stated this');
  expect(host.textContent).toContain('Checking draft date');
  expect(host.textContent).not.toContain('Load space before taking action');
  expect((host.querySelector('[data-focus="draft:d:1:drop"]') as HTMLButtonElement).disabled).toBe(false);
  expect((host.querySelector('[data-focus="draft:d:1:confirm"]') as HTMLButtonElement).disabled).toBe(true);
  resolveDates?.({ err: 'state_unavailable' });
  await vi.waitFor(() => expect(host.textContent).toContain('Draft date could not be read'));
  expect(host.textContent).toContain('Could not check whether you already stated this');
  dispose();
});

test('s661_r2_P2_6_kind_labels_are_marked_as_mod_text', async () => {
  const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: 'local/rating#rating.verified', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating', prov: { capability: 'local/rating', source: 'test' } };
  window.watane = { call: async (name: string) => name === 'api.drafts' ? { ok: [draft] } : name === 'owner.access' ? { ok: [access('local/rating', ['local/rating#rating.verified'])] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('.asks .kinds code')).not.toBeNull());
  expect(host.querySelector('.asks .kinds code')?.textContent).toBe('verified');
  expect(host.querySelector('#draft-list .eyebrow code')?.textContent).toBe('verified');
  dispose();
});

test('s661_r2_P2_7_roles_use_the_page_publisher_label', async () => {
  const key = 'q2w4e6r8t1y3u5i7o9p2a4s6d8f0g1h3j5k7l9z2x4c6v8b0n1m3b5v7';
  const role = { identity: `${key}/rating`, name: 'reviewer', profile: 'careful', worklist: `${key}/rating#rating.todo`, 'item-kind': `${key}/rating#subject.item`, 'output-kind': `${key}/rating#rating.score`, basis: 'opinion', mode: 'draft', enabled: false };
  window.watane = { call: async (name: string) => name === 'api.roles' ? { ok: [role] } : name === 'owner.self-identity' ? { ok: 'local/attitudes' } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('section[aria-labelledby="roles-title"] .mod-label')).not.toBeNull());
  const card = host.querySelector('section[aria-labelledby="roles-title"] article')!;
  expect(card.textContent).toContain('Another publisher');
  expect(card.querySelector('.mod-label code')?.textContent).toContain('q2w4e6r8');
  dispose();
});

test('s661_r2_P2_8_for_mod_is_named_once_and_approved_self_kinds_are_visible', async () => {
  const kind = 'local/rating#rating.score';
  const row = { id: 'a:1', space: 'default', subject: 's:1', kind, author: 'self', voice: 'agent:local/rating/for:local/triage', basis: 'opinion', value: [1], seq: 1, state: 'stated', prov: { capability: 'local/rating', source: 'test' } };
  window.watane = { call: async (name: string) => {
    if (name === 'owner.access') return { ok: [{ ...access('local/rating', [kind], [kind]), 'approved-reads': [kind], 'approved-writes': [kind] }] };
    if (name === 'api.current') return { ok: [row] };
    if (name === 'api.attributions') return { ok: [{ id: 'a:1', 'stated-by': 'local/rating', 'named-mod': 'local/triage' }] };
    return { ok: [] };
  }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('.attitude-list .author-line')).not.toBeNull());
  const author = host.querySelector('.attitude-list .author-line')!.textContent ?? '';
  expect(author.match(/for “Triage”/g)).toHaveLength(1);
  const card = host.querySelector('section[aria-labelledby="access-title"] article')!;
  expect(card.textContent).toContain('For approved write kinds: score');
  dispose();
});

test('s661_r1_F1_3_draft_proposer_shows_publisher_and_key_outside_details', async () => {
  const publisher = 'q2w4e6r8t1y3u5i7o9p2a4s6d8f0g1h3j5k7l9z2x4c6v8b0n1m3b5v7';
  const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: `${publisher}/rating#score`, value: [1], basis: 'opinion', author: 'self', voice: `agent:${publisher}/rating`, prov: { capability: `${publisher}/rating`, source: 'test' } };
  window.watane = { call: async (name: string) => name === 'api.drafts' ? { ok: [draft] } : name === 'owner.self-identity' ? { ok: 'abcdefgh1234567890/attitudes' } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('#draft-list article > p:not(.eyebrow)')).not.toBeNull());
  const line = host.querySelector('#draft-list article > p:not(.eyebrow)')!;
  expect(line.textContent).toContain('Another publisher');
  expect(line.querySelector('code')?.textContent).toContain('q2w4e6r8');
  dispose();
});

test('s661_r1_F1_4_draft_replacement_uses_owner_answer_even_without_access_or_current_list', async () => {
  let answer: ((value: { ok: { id: string; 'drafted-at': number | null; 'replaces-self': boolean }[] }) => void) | undefined;
  const pending = new Promise<{ ok: { id: string; 'drafted-at': number | null; 'replaces-self': boolean }[] }>(resolve => { answer = resolve; });
  const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: 'local/rating#score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating', prov: { capability: 'local/rating', source: 'test' } };
  window.watane = { call: async (name: string) => name === 'api.drafts' ? { ok: [draft] } : name === 'owner.draft-dates' ? pending : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const button = () => host.querySelector('[data-focus="draft:d:1:confirm"]') as HTMLButtonElement;
  await vi.waitFor(() => expect(button()).not.toBeNull());
  expect(button().disabled).toBe(true);
  answer?.({ ok: [{ id: 'd:1', 'drafted-at': null, 'replaces-self': true }] });
  await vi.waitFor(() => expect(button().textContent).toBe('Replace mine with this'));
  expect(host.textContent).toContain('You have already stated this yourself');
  dispose();
});

test('s661_r1_F1_4_host_refusal_turns_confirm_into_explicit_replace_without_losing_edit', async () => {
  const decisions: unknown[] = [];
  const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: 'local/rating#score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating', prov: { capability: 'local/rating', source: 'test' } };
  window.watane = { call: async (name: string, args: unknown) => {
    if (name === 'api.drafts') return { ok: [draft] };
    if (name === 'owner.draft-dates') return { ok: [{ id: 'd:1', 'drafted-at': null, 'replaces-self': false }] };
    if (name === 'owner.confirm') { decisions.push(args); return decisions.length === 1 ? { err: 'self_statement_exists' } : { ok: null }; }
    if (name === 'api.current') return { err: 'not_granted' };
    return { ok: [] };
  }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const button = () => host.querySelector('[data-focus="draft:d:1:confirm"]') as HTMLButtonElement;
  await vi.waitFor(() => expect(button()?.disabled).toBe(false));
  const edit = host.querySelector('#draft-list textarea') as HTMLTextAreaElement;
  edit.value = '2a'; edit.dispatchEvent(new Event('input', { bubbles: true }));
  button().click();
  await vi.waitFor(() => expect(button().textContent).toBe('Replace mine with this'));
  expect(host.textContent).toContain('You have already stated this yourself');
  expect(edit.value).toBe('2a');
  button().click();
  await vi.waitFor(() => expect(decisions).toHaveLength(2));
  await vi.waitFor(() => expect(host.textContent).toContain('Draft confirmed. If your statement was still current, this draft replaced it.'));
  expect(decisions).toEqual([
    { space: 'default', decisions: [{ id: 'd:1', action: 'confirm', value: [42] }] },
    { space: 'default', decisions: [{ id: 'd:1', action: 'replace', value: [42] }] },
  ]);
  dispose();
});

test('s661_r1_F1_4_failed_owner_review_never_enables_plain_confirm', async () => {
  const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: 'local/rating#score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating', prov: { capability: 'local/rating', source: 'test' } };
  window.watane = { call: async (name: string) => name === 'api.drafts' ? { ok: [draft] } : name === 'owner.draft-dates' ? { err: 'state_unavailable' } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('Could not check whether you already stated this'));
  expect((host.querySelector('[data-focus="draft:d:1:confirm"]') as HTMLButtonElement).disabled).toBe(true);
  dispose();
});

test('s661_r1_P1_1_approved_link_focuses_its_card_and_keeps_waiting_primary', async () => {
  history.replaceState(null, '', '/?space=default&mod=local%2Fapproved');
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: [{ ...access('local/approved', [], ['local/approved#score']), 'approved-writes': ['local/approved#score'] }, access('local/waiting', ['local/waiting#score'])] } : name === 'owner.self-state-access' ? { ok: ['local/approved'] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(document.activeElement?.getAttribute('data-identity')).toBe('local/approved'));
  expect(host.querySelector('button.pri')?.getAttribute('data-focus')).toBe('access:local/waiting:approve-all');
  dispose();
});

test('s661_r1_P1_3_reads_access_before_subject_titles_and_caches_titles_per_space', async () => {
  let changed = () => {};
  const calls: string[] = [];
  const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: 'local/rating#score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating', prov: { capability: 'local/rating', source: 'test' } };
  window.watane = { call: async (name: string) => { calls.push(name); return name === 'api.drafts' ? { ok: [draft] } : name === 'api.get' ? { ok: { title: 'Bridge' } } : { ok: [] }; }, on: (handler: (event: { type: string }) => void) => { changed = () => handler({ type: 'changed' }); } } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('Bridge'));
  expect(calls.indexOf('owner.access')).toBeLessThan(calls.indexOf('api.get'));
  changed(); changed();
  await vi.waitFor(() => expect(calls.filter(name => name === 'api.roles').length).toBeGreaterThan(1));
  expect(calls.filter(name => name === 'api.get')).toHaveLength(1);
  dispose();
});

test('s661_r1_F1_5_draft_date_uses_persons_local_zone', async () => {
  vi.stubEnv('TZ', 'Europe/Amsterdam');
  try {
    const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: 'local/rating#score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating', prov: { capability: 'local/rating', source: 'test' } };
    window.watane = { call: async (name: string) => name === 'api.drafts' ? { ok: [draft] } : name === 'owner.draft-dates' ? { ok: [{ id: 'd:1', 'drafted-at': Date.UTC(2027, 0, 1, 16, 21), 'replaces-self': false }] } : { ok: [] }, on: () => {} } as never;
    const host = document.createElement('div'); document.body.append(host);
    const dispose = render(() => <App />, host);
    await vi.waitFor(() => expect(host.textContent).toContain('Drafted 1 January 2027'));
    expect(host.querySelector('#draft-list article > p:not(.eyebrow)')?.textContent).toContain('17:21');
    dispose();
  } finally { vi.unstubAllEnvs(); }
});

test('s661_ac1_F_SAF_1_same_named_publishers_show_full_keys_and_authenticated_relation', async () => {
  const first = '8h4k2m9xv6c1r5n3j7y0p2b8d4f6g9s1a3l5e7u0i2o4t3w7q5zd';
  const second = 'q2w4e6r8t1y3u5i7o9p2a4s6d8f0g1h3j5k7l9z2x4c6v8b0n1m3b5v7';
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: [access(`${first}/ranking`, [`${first}/ranking#ranking.prior`]), access(`${second}/ranking`, [`${first}/ranking#ranking.prefer`])] } : name === 'owner.self-identity' ? { ok: `${first}/attitudes` } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelectorAll('section[aria-labelledby="access-title"] article')).toHaveLength(2));
  const cards = Array.from(host.querySelectorAll('section[aria-labelledby="access-title"] article'));
  expect(cards[0].textContent).toContain('Same publisher as Attitudes');
  expect(cards[1].textContent).toContain('Another publisher');
  expect(cards[0].textContent).toContain(`${first}/ranking`);
  expect(cards[1].textContent).toContain(`${second}/ranking`);
  dispose();
});

test('s661_ac2_F_SAF_1_link_focuses_known_mod_action', async () => {
  history.replaceState(null, '', '/?space=default&mod=local%2Frating');
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: [access('local/rating', [], ['local/rating#rating.score'])] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(document.activeElement?.getAttribute('data-focus')).toBe('access:local/rating:approve-all'));
  dispose();
});

test('s661_ac2_F_SAF_1_unknown_mod_link_uses_stored_page_content_only', async () => {
  history.replaceState(null, '', '/?space=default&mod=local%2Funknown&label=Impostor');
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: [access('local/rating', ['local/rating#rating.score'])] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('section[aria-labelledby="access-title"] article')).not.toBeNull());
  expect(host.textContent).toContain('Rating');
  expect(host.textContent).not.toContain('Impostor');
  expect(host.querySelector('.came')).toBeNull();
  dispose();
});

test('s661_ac3_F_AGT_2_edit_survives_change_events_before_and_after_action_reply', async () => {
  let changed = () => {};
  const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: 'local/rating#rating.score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating/for:local/triage', prov: { capability: 'local/rating', source: 'test' }, seq: 1, state: 'draft' };
  window.watane = { call: async (name: string) => name === 'api.drafts' ? { ok: [draft] } : name === 'api.get' ? { ok: { title: 'Bridge' } } : { ok: [] }, on: (handler: (event: { type: string }) => void) => { changed = () => handler({ type: 'changed' }); } } as never;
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

test('s661_ac3_F_AGT_2_action_note_and_typed_number_survive_events_on_both_sides_of_reply', async () => {
  let changed = () => {};
  let reply: (() => void) | undefined;
  const pending = new Promise<void>(resolve => { reply = resolve; });
  const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: 'local/rating#rating.score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating', prov: { capability: 'local/rating', source: 'test' }, seq: 1, state: 'draft' };
  window.watane = { call: async (name: string) => {
    if (name === 'api.drafts') return { ok: [draft] };
    if (name === 'owner.access') return { ok: [access('local/rating', [], ['local/rating#rating.score'])] };
    if (name === 'owner.approve') { await pending; return { ok: null }; }
    return { ok: [] };
  }, on: (handler: (event: { type: string }) => void) => { changed = () => handler({ type: 'changed' }); } } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('#draft-list textarea')).not.toBeNull());
  const edit = host.querySelector('#draft-list textarea') as HTMLTextAreaElement;
  edit.value = '2a'; edit.dispatchEvent(new Event('input', { bubbles: true }));
  (host.querySelector('[data-focus="access:local/rating:approve-all"]') as HTMLButtonElement).click();
  changed(); changed();
  reply?.();
  await vi.waitFor(() => expect(host.textContent).toContain('Approved all requested access'));
  changed(); changed();
  await vi.waitFor(() => expect((host.querySelector('#draft-list textarea') as HTMLTextAreaElement).value).toBe('2a'));
  expect(host.textContent).toContain('Approved all requested access');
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

test('s665_p31_bare_kind_has_no_false_owner', async () => {
  const kind = 'rating.score';
  const row = { id: 'a:1', space: 'default', subject: 's:1', kind, author: 'self', voice: 'self', basis: 'opinion', value: [1], seq: 1, state: 'stated', prov: { capability: 'local/rating', source: 'test' } };
  const draft = { ...row, id: 'd:1', state: 'draft', voice: 'agent:local/rating' };
  window.watane = { call: async (name: string) => name === 'api.current' ? { ok: [row] } : name === 'api.drafts' ? { ok: [draft] } : name === 'owner.access' ? { ok: [access('local/rating', [kind])] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('.attitude-list .author-line')).not.toBeNull());
  expect(host.querySelector('#draft-list .eyebrow')?.textContent).not.toContain('an owner named');
  expect(host.querySelector('.attitude-list .author-line')?.textContent).not.toContain('an owner named');
  dispose();
});

test('s665_p32_consent_uses_card_kind_spelling', async () => {
  const kinds = ['local/ranking#subject.item', 'local/ranking#triage.item'];
  const row = { ...access('local/ranking', kinds, kinds), 'approved-writes': [kinds[1]] };
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: [row] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('.actions .kinds')).not.toBeNull());
  expect(host.querySelector('.asks .kinds')?.textContent).toBe('subject.item');
  expect(host.querySelector('.approved .kinds')?.textContent).toContain('triage.item');
  expect(host.querySelector('.actions .kinds')?.textContent).toBe('For approved write kinds: triage.item');
  dispose();
});

test('s665_p35_focus_and_status_move_to_new_change_note', async () => {
  let rows = [access('local/ranking', ['local/ranking#one'])];
  let changed = () => {};
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: rows } : { ok: [] }, on: (handler: (event: { type: string }) => void) => { changed = () => handler({ type: 'changed' }); } } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const approve = () => host.querySelector('[data-focus="access:local/ranking:approve-all"]') as HTMLButtonElement;
  await vi.waitFor(() => expect(approve()).not.toBeNull());
  approve().focus();
  rows = [access('local/ranking', ['local/ranking#one', 'local/ranking#two'])]; changed();
  await vi.waitFor(() => expect(host.textContent).toContain('This request changed'));
  expect(document.activeElement?.getAttribute('data-focus')).toBe('access:local/ranking:acknowledge');
  (document.activeElement as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.textContent).toContain('Nothing was approved yet'));
  rows = [access('local/ranking', ['local/ranking#one', 'local/ranking#two', 'local/ranking#three'])]; changed();
  await vi.waitFor(() => expect(host.textContent).toContain('This request changed'));
  expect(host.textContent).not.toContain('Nothing was approved yet');
  dispose();
});

for (const before of [0, 1, 2, 3]) {
  test(`s665_F_AGT_2_${before}_events_before_reply_preserve_note_and_typed_number`, async () => {
    let changed = () => {};
    let reply: (() => void) | undefined;
    const pending = new Promise<void>(resolve => { reply = resolve; });
    const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: 'local/rating#rating.score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating', prov: { capability: 'local/rating', source: 'test' }, seq: 1, state: 'draft' };
    let reads = 0;
    window.watane = { call: async (name: string) => {
      if (name === 'api.drafts') { reads++; return { ok: [draft] }; }
      if (name === 'owner.access') return { ok: [access('local/rating', [], ['local/rating#rating.score'])] };
      if (name === 'owner.approve') { await pending; return { ok: null }; }
      return { ok: [] };
    }, on: (handler: (event: { type: string }) => void) => { changed = () => handler({ type: 'changed' }); } } as never;
    const host = document.createElement('div'); document.body.append(host);
    const dispose = render(() => <App />, host);
    await vi.waitFor(() => expect(host.querySelector('#draft-list textarea')).not.toBeNull());
    const edit = host.querySelector('#draft-list textarea') as HTMLTextAreaElement;
    edit.value = '2a'; edit.dispatchEvent(new Event('input', { bubbles: true }));
    (host.querySelector('[data-focus="access:local/rating:approve-all"]') as HTMLButtonElement).click();
    for (let i = 0; i < before; i++) changed();
    reply?.();
    await vi.waitFor(() => expect(host.textContent).toContain('Approved all requested access'));
    for (let i = before; i < 3; i++) changed();
    await vi.waitFor(() => expect(reads).toBeGreaterThanOrEqual([4, 5, 5, 4][before]));
    await vi.waitFor(() => expect((host.querySelector('#draft-list textarea') as HTMLTextAreaElement).value).toBe('2a'));
    expect(host.textContent).toContain('Approved all requested access');
    dispose();
  });
}


test('s665_p33_same_space_reload_keeps_shown_access_action_and_waits_for_draft_check', async () => {
  const draft = { id: 'd:1', space: 'default', subject: 's:1', kind: 'local/rating#score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating', prov: { capability: 'local/rating', source: 'test' } };
  let finish: ((result: { ok: typeof draft[] }) => void) | undefined;
  const pending = new Promise<{ ok: typeof draft[] }>(resolve => { finish = resolve; });
  let reload = false;
  window.watane = { call: async (name: string) => {
    if (name === 'api.drafts') return reload ? pending : { ok: [draft] };
    if (name === 'owner.access') return { ok: [access('local/rating', [], ['local/rating#score'])] };
    if (name === 'owner.draft-dates') return { ok: [{ id: 'd:1', 'drafted-at': null, 'replaces-self': false }] };
    return { ok: [] };
  }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const approve = () => host.querySelector('[data-focus="access:local/rating:approve-all"]') as HTMLButtonElement;
  const confirm = () => host.querySelector('[data-focus="draft:d:1:confirm"]') as HTMLButtonElement;
  await vi.waitFor(() => expect(confirm()?.disabled).toBe(false));
  reload = true;
  (host.querySelector('.controls button') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(confirm().disabled).toBe(true));
  expect(approve().disabled).toBe(false);
  finish?.({ ok: [draft] });
  await vi.waitFor(() => expect(confirm().disabled).toBe(false));
  dispose();
});
