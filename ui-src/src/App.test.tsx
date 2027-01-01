/** Owner page space binding, owned by design/TECHNICAL.md sections 6–7. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';
import { parseValue } from './value';

test('ac2 accepts edited bytes and rejects malformed values', () => {
  expect(parseValue('00 ff 2a')).toEqual([0, 255, 42]);
  expect(parseValue('0')).toBeNull();
  expect(parseValue('gg')).toBeNull();
});

test('s290 loads a nonempty space on Enter and reports approval', async () => {
  const calls: string[] = [];
  window.watane = { call: async name => {
    calls.push(name);
    if (name === 'api.drafts' || name === 'api.roles') return { ok: [] };
    if (name === 'owner.access') return { ok: [{ identity: 'local/rater', 'declared-reads': ['item'], 'declared-writes': [], 'approved-reads': ['item'], 'approved-writes': [] }] };
    return { ok: null };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(button('Approve selected')?.disabled).toBe(false));
  const input = host.querySelector('#space') as HTMLInputElement;
  input.value = ''; input.dispatchEvent(new Event('input', { bubbles: true }));
  button('Load space').click();
  await vi.waitFor(() => expect(host.querySelector('[role="alert"]')?.textContent).toContain('space name'));
  input.value = 'b'; input.dispatchEvent(new Event('input', { bubbles: true }));
  input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
  await vi.waitFor(() => expect(button('Approve selected').disabled).toBe(false));
  button('Approve selected').click();
  await vi.waitFor(() => expect(host.textContent).toContain('Approved access for “Rater” (A build of your own · your build) in b.'));
  expect(calls).toContain('owner.approve');
  dispose();
});

const tick = () => new Promise(resolve => setTimeout(resolve, 0));
const button = (label: string) => Array.from(document.querySelectorAll('button')).find(node => node.textContent === label) as HTMLButtonElement;

afterEach(() => { document.body.replaceChildren(); localStorage.clear(); vi.restoreAllMocks(); });

test('s626_ac1_ac2_F_AGT_6_old_access_upgrade_and_statement_attribution', async () => {
  const calls: { name: string; args: unknown }[] = [];
  let allowed = false;
  window.watane = { call: async (name, args) => {
    calls.push({ name, args });
    if (name === 'api.drafts' || name === 'api.roles' || name === 'api.claims') return { ok: [] };
    if (name === 'owner.access') return { ok: [{ identity: 'local/rating', 'declared-reads': ['local/rating#subject.item'], 'declared-writes': ['local/rating#rating.score'], 'approved-reads': ['local/rating#subject.item'], 'approved-writes': ['local/rating#rating.score'] }] };
    if (name === 'owner.self-state-access') return { ok: allowed ? ['local/rating'] : [] };
    if (name === 'owner.allow-self-state') { allowed = true; return { ok: null }; }
    if (name === 'api.current') return { ok: [{ id: 'a:1', space: 'default', subject: 'x:1', kind: 'local/rating#rating.score', author: 'self', voice: 'self', basis: 'opinion', value: [8], seq: 1, state: 'stated', prov: { capability: 'local/rating', source: 'direct' } }] };
    if (name === 'api.attributions') return { ok: [{ id: 'a:1', 'stated-by': 'local/rating', 'named-mod': 'local/triage' }] };
    if (name === 'api.get') return { ok: { title: 'Release' } };
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('This mod may draft for you, but not state as you.'));
  expect(host.textContent).not.toContain('If you approve writing, this mod can also state these as you.');
  expect(host.textContent).toContain('an older approval may still need your consent.');
  await vi.waitFor(() => expect(host.textContent).toContain('You, stated by “Rating” (A build of your own · your build) for “Triage”'));
  expect(host.querySelector('.attitude-list .kit-voice')?.textContent).toContain('You, stated by “Rating”');
  button('Let this mod state as you').click();
  await vi.waitFor(() => expect(host.textContent).not.toContain('This mod may draft for you, but not state as you.'));
  expect(button('Let this mod state as you')).toBeUndefined();
  expect(document.activeElement).toBe(button('Withdraw access'));
  expect(calls.find(call => call.name === 'owner.allow-self-state')?.args).toEqual({ space: 'default', identity: 'local/rating' });
  dispose();
});

test('s626 D1.1 notice appears only before a first write approval', async () => {
  const access = [
    { identity: 'local/fresh', 'declared-reads': [], 'declared-writes': ['local/fresh#rating.score'], 'approved-reads': [], 'approved-writes': [] },
    { identity: 'local/old', 'declared-reads': [], 'declared-writes': ['local/old#rating.score'], 'approved-reads': [], 'approved-writes': ['local/old#rating.score'] },
    { identity: 'local/reader', 'declared-reads': ['local/reader#subject.item'], 'declared-writes': [], 'approved-reads': [], 'approved-writes': [] },
  ];
  window.watane = { call: async (name: string) => name === 'owner.access' ? { ok: access } : name === 'owner.self-state-access' ? { ok: [] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelectorAll('section[aria-labelledby="access-title"] article').length).toBe(3));
  const cards = Array.from(host.querySelectorAll('section[aria-labelledby="access-title"] article'));
  const card = (name: string) => cards.find(item => item.querySelector('.mod-name')?.textContent === name)!;
  expect(card('Fresh').querySelector('.access-warning')?.textContent).toContain('State its own 1 kind');
  expect(card('Old').querySelector('.access-warning')).toBeNull();
  expect(card('Old').textContent).toContain('This mod may draft for you, but not state as you.');
  expect(card('Reader').querySelector('.access-warning')).toBeNull();
  dispose();
});

test('ac1_F_SHW_5_demo_worklist_claims_in_place_and_marks_active_claims', async () => {
  const calls: { name: string; args: unknown }[] = [];
  let claims: { item: string; worklist: string; holder: string; expires: number }[] = [];
  let enabled = false;
  window.watane = { call: async (name, args) => {
    calls.push({ name, args });
    if (name === 'api.drafts') return { ok: [] };
    if (name === 'owner.access') return { ok: [] };
    if (name === 'api.roles') return { ok: [{ identity: 'local/rater', name: 'rater', profile: 'fixture', worklist: 'local/rater#rating.todo', 'item-kind': 'local/rater#subject.item', 'output-kind': 'local/rater#rating.score', basis: 'assessment', mode: 'stated', enabled }] };
    if (name === 'owner.enable-role') { enabled = true; return { ok: null }; }
    if (name === 'api.claims') return { ok: claims };
    if (name === 'api.claim') { claims = [{ item: 'local/rater#subject.item:1', worklist: 'local/rater#rating.todo', holder: 'self', expires: Date.now() + 60000 }]; return { ok: null }; }
    if (name === 'api.get') return { ok: { title: 'Release' } };
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.textContent).toContain('rater'));
  const input = host.querySelector('#demo-item') as HTMLInputElement;
  input.value = 'local/rater#subject.item:1'; input.dispatchEvent(new Event('input', { bubbles: true }));
  // R1.1: disabled roles must not supply a demo worklist row.
  expect(host.querySelector('.kit-worklist button')).toBeNull();
  button('Enable role').click();
  await vi.waitFor(() => expect(host.querySelector('.kit-worklist button')?.textContent).toBe('Take item'));
  (host.querySelector('.kit-worklist button') as HTMLButtonElement).click();
  // F-SHW-5: the row stays on this page and shows the in-place claim.
  await vi.waitFor(() => expect(host.querySelector('.kit-worklist button')?.textContent).toBe('Taken'));
  expect(calls.find(call => call.name === 'api.claim')?.args).toEqual({ space: 'default', worklist: 'local/rater#rating.todo', item: 'local/rater#subject.item:1', ttl: 60000 });
  dispose();
});

test('F-ATT-2 F-APP-4 s329_ac1_ac2 opens a linked own attitude and retracts it', async () => {
  history.replaceState(null, '', '?space=default&subject=s%3A1&kind=rating%23score');
  const scrolled: Element[] = [];
  Element.prototype.scrollIntoView = function (this: Element) { scrolled.push(this); };
  let present = true;
  const calls: { name: string; args: unknown }[] = [];
  window.watane = { call: async (name, args) => {
    calls.push({ name, args });
    if (name === 'api.drafts' || name === 'api.roles') return { ok: [] };
    if (name === 'owner.access') return { ok: [{ identity: 'rating', 'declared-reads': ['rating#score'], 'declared-writes': [], 'approved-reads': ['rating#score'], 'approved-writes': [] }] };
    if (name === 'api.current') return { ok: [...(present ? [{ id: 'a:1', space: 'default', subject: 's:1', kind: 'rating#score', author: 'self', voice: 'agent:rating/role/profile', basis: 'assessment', value: [1], seq: 1, state: 'stated', prov: { capability: 'rating', source: 'test' } }] : []), { id: 'a:2', space: 'default', subject: 's:2', kind: 'rating#score', author: 'other', voice: 'self', basis: 'opinion', value: [2], seq: 2, state: 'stated', prov: { capability: 'rating', source: 'test' } }] };
    if (name === 'api.get') return { ok: { title: 'Linked item' } };
    if (name === 'owner.retract') { present = false; return { ok: null }; }
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('.linked-attitude h3')?.textContent).toBe('Linked item'));
  expect(scrolled).toContain(host.querySelector('.linked-attitude'));
  expect(host.querySelectorAll('.attitude-list button[data-focus]').length).toBe(1);
  button('Retract').click();
  await vi.waitFor(() => expect(host.textContent).toContain('You retracted it.'));
  expect(host.querySelector('.attitude-list #attitude-a\\:1')).toBeNull();
  expect(host.querySelectorAll('.attitude-list li').length).toBe(1);
  await vi.waitFor(() => expect(document.activeElement).toBe(host.querySelector('#attitudes-title')));
  expect(calls.find(call => call.name === 'owner.retract')?.args).toEqual({ space: 'default', id: 'a:1' });
  dispose();
  history.replaceState(null, '', '/');
});

test('s626 statement rows keep role, profile and judge apart', async () => {
  const row = (id: string, voice: string) => ({ id, space: 'default', subject: 'x:1', kind: 'local/delib#rating.score', author: 'self', voice, basis: 'assessment', value: [8], seq: 1, state: 'stated', prov: { capability: 'local/delib', space: 'default', source: 'role' } });
  window.watane = { call: async (name: string) => {
    if (name === 'owner.access') return { ok: [{ identity: 'local/delib', 'declared-reads': ['local/delib#rating.score'], 'declared-writes': [], 'approved-reads': ['local/delib#rating.score'], 'approved-writes': [] }] };
    if (name === 'api.current') return { ok: [row('a:1', 'agent:local/delib/rater/careful'), row('a:2', 'agent:local/delib/rater/quick'), row('a:3', 'agent:local/delib/rater/careful/judge/jev'), row('a:4', 'agent:local/delib/rater/careful/judge/kim')] };
    if (name === 'api.attributions') return { ok: [] };
    if (name === 'api.get') return { ok: { title: 'T' } };
    return { ok: [] };
  }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelectorAll('.attitude-list .author-line').length).toBe(4));
  const lines = Array.from(host.querySelectorAll('.attitude-list .author-line'), node => node.textContent);
  expect(new Set(lines).size).toBe(4);
  expect(lines.join('\n')).toContain('careful · judge jev');
  dispose();
});

test('s626 a space with more than 1024 current attitudes still lists them', async () => {
  const rows = Array.from({ length: 1025 }, (_, index) => ({ id: `a:${index}`, space: 'default', subject: 'x:1', kind: 'local/rating#rating.score', author: 'self', voice: `agent:local/rating/for:local/m${index}`, basis: 'opinion', value: [1], seq: index, state: 'stated', prov: { capability: 'local/rating', source: 'direct' } }));
  const chunks: number[] = [];
  window.watane = { call: async (name: string, args: unknown) => {
    if (name === 'owner.access') return { ok: [{ identity: 'local/rating', 'declared-reads': ['local/rating#rating.score'], 'declared-writes': [], 'approved-reads': ['local/rating#rating.score'], 'approved-writes': [] }] };
    if (name === 'api.current') return { ok: rows };
    if (name === 'api.attributions') { chunks.push((args as { ids: string[] }).ids.length); return { err: 'unavailable' }; }
    if (name === 'api.get') return { ok: { title: 'T' } };
    return { ok: [] };
  }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelectorAll('.attitude-list li').length).toBe(1025));
  expect(chunks).toEqual([1024, 1]);
  expect(host.textContent).not.toContain('Attitudes could not be loaded');
  expect(host.querySelector('.attitude-list .author-line')?.textContent).not.toContain(' for local/m0 (named, not checked)');
  dispose();
});

test('s626 a confirmed draft names the drafter without calling them the stater', async () => {
  window.watane = { call: async (name: string) => {
    if (name === 'owner.access') return { ok: [{ identity: 'local/rating', 'declared-reads': ['local/rating#rating.score'], 'declared-writes': [], 'approved-reads': ['local/rating#rating.score'], 'approved-writes': [] }] };
    if (name === 'api.current') return { ok: [{ id: 'a:29', space: 'default', subject: 'x:1', kind: 'local/rating#rating.score', author: 'self', voice: 'self', basis: 'opinion', value: [1], seq: 29, state: 'stated', prov: { capability: 'local/rating', source: 'agent-assisted:a:7' } }] };
    if (name === 'api.attributions') return { ok: [{ id: 'a:29', 'stated-by': 'page', 'named-mod': null }] };
    if (name === 'api.get') return { ok: { title: 'T' } };
    return { ok: [] };
  }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelector('.attitude-list .author-line')?.textContent).toContain('You, confirmed from a draft by “Rating”'));
  expect(host.querySelector('.attitude-list .author-line')?.textContent).not.toContain('stated by “Rating”');
  dispose();
});

test('ac2 owner review uses kit while actions stay bound to the loaded space', async () => {
  const calls: { name: string; args: unknown }[] = [];
  window.watane = {
    call: async (name, args) => {
      calls.push({ name, args });
      const space = (args as { space?: string }).space;
      if (name === 'api.drafts') return { ok: [{ id: `${space}-draft`, space, subject: 's:1', kind: 'rating.score', value: [1], basis: 'assessment', author: 'self', voice: 'agent:rater/test', prov: { capability: 'local/rater', source: 'test' } }] };
      if (name === 'owner.draft-dates') return { ok: [{ id: `${space}-draft`, 'drafted-at': null, 'replaces-self': false }] };
      if (name === 'owner.access') return { ok: [{ identity: 'local/rater', 'declared-reads': ['item'], 'declared-writes': [], 'approved-reads': ['item'], 'approved-writes': [] }] };
      return { ok: null };
    },
    on: () => {},
  };
  const host = document.createElement('div');
  document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(button('Approve selected').disabled).toBe(false));
  expect(host.textContent).toContain('Basis');
  expect(host.textContent).toContain('assessment');
  expect(host.textContent).toContain('Agent voice');
  expect(host.querySelector('table')).toBeNull();
  const input = document.querySelector('#space') as HTMLInputElement;
  input.value = 'b';
  input.dispatchEvent(new Event('input', { bubbles: true }));
  await tick();
  for (const label of ['Approve selected', 'Withdraw access', 'Remove declaration', 'Confirm', 'Drop']) {
    expect(button(label).disabled).toBe(true);
    button(label).click();
  }
  expect(calls.every(call => !call.name.startsWith('owner.') || ['owner.access', 'owner.self-identity', 'owner.self-state-access', 'owner.draft-dates', 'owner.followed'].includes(call.name))).toBe(true);
  button('Load space').click();
  await vi.waitFor(() => expect(button('Approve selected').disabled).toBe(false));
  button('Approve selected').click();
  await vi.waitFor(() => expect(calls.some(call => call.name === 'owner.approve')).toBe(true));
  await vi.waitFor(() => expect(button('Confirm').disabled).toBe(false));
  button('Confirm').click();
  await vi.waitFor(() => expect(calls.some(call => call.name === 'owner.confirm')).toBe(true));
  expect(calls.filter(call => ['owner.approve', 'owner.confirm'].includes(call.name)).map(call => (call.args as { space: string }).space)).toEqual(['b', 'b']);
  dispose();
});

test('ac2 role controls enable and disable only in the loaded space', async () => {
  // F-APP-3 (part: which roles run, only; frame and who may add wait on F-APP-1, muted voices on F-AGT-4): the page enables and then disables a role in the loaded space.
  const calls: { name: string; args: unknown }[] = [];
  let enabled = false;
  window.watane = {
    call: async (name, args) => {
      calls.push({ name, args });
      if (name === 'api.drafts' || name === 'owner.access') return { ok: [] };
      if (name === 'api.roles') return { ok: [{ identity: 'local/rater', name: 'reviewer', profile: 'careful', worklist: 'pending', 'item-kind': 'item', 'output-kind': 'score', basis: 'assessment', mode: 'draft', enabled }] };
      if (name === 'owner.enable-role') { enabled = (args as { enabled: boolean }).enabled; return { ok: null }; }
      return { ok: null };
    },
    on: () => {},
  };
  const host = document.createElement('div');
  document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(button('Enable role')).toBeDefined());
  expect(host.textContent).toContain('reviewer');
  const input = document.querySelector('#space') as HTMLInputElement;
  input.value = 'b';
  input.dispatchEvent(new Event('input', { bubbles: true }));
  await tick();
  expect(button('Enable role').disabled).toBe(true);
  button('Load space').click();
  await vi.waitFor(() => expect(button('Enable role').disabled).toBe(false));
  button('Enable role').click();
  await vi.waitFor(() => expect(button('Disable role')).toBeDefined());
  button('Disable role').click();
  await vi.waitFor(() => expect(button('Enable role')).toBeDefined());
  expect(calls.filter(call => call.name === 'owner.enable-role').map(call => call.args)).toEqual([
    { space: 'b', identity: 'local/rater', name: 'reviewer', enabled: true },
    { space: 'b', identity: 'local/rater', name: 'reviewer', enabled: false },
  ]);
  dispose();
});

test('s262 r1 F1.1 the page shows at most one primary action', async () => {
  let drafts = [0, 1].map(n => ({ id: `d${n}`, space: 'default', subject: `s:${n}`, kind: 'rating.score', value: [n], basis: 'assessment', author: 'self', voice: 'agent:rater/test', prov: { capability: 'local/rater', source: 'test' } }));
  window.watane = {
    call: async name => {
      if (name === 'api.drafts') return { ok: drafts };
      if (name === 'owner.access') return { ok: [{ identity: 'local/rater', 'declared-reads': ['item'], 'declared-writes': [], 'approved-reads': [], 'approved-writes': [] }] };
      if (name === 'api.roles') return { ok: [{ identity: 'local/rater', name: 'reviewer', profile: 'careful', worklist: 'pending', 'item-kind': 'item', 'output-kind': 'score', basis: 'assessment', mode: 'draft', enabled: false }] };
      return { ok: null };
    },
    on: () => {},
  };
  const host = document.createElement('div');
  document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(host.querySelectorAll('button').length).toBeGreaterThan(0));
  await vi.waitFor(() => expect(button('Enable role')).toBeDefined());
  await vi.waitFor(() => expect(host.querySelectorAll('li article h3').length).toBe(2));
  expect(button('Approve selected')).toBeDefined();
  expect(button('Replay cassette')).toBeDefined();
  const primaries = () => Array.from(host.querySelectorAll('button.pri'));
  expect(primaries().length).toBe(1);
  expect(primaries()[0].textContent).toBe('Approve all of this');
  drafts = [];
  button('Load space').click();
  await vi.waitFor(() => expect(host.querySelector('#draft-list li')).toBeNull());
  expect(primaries().map(node => node.textContent)).toEqual(['Approve all of this']);
  dispose();
});

test('s661_r1_F1_8_first_draft_then_load_space_is_primary_without_waiting_access', async () => {
  let drafts = [{ id: 'd1', space: 'default', subject: 's:1', kind: 'local/rating#score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:local/rating', prov: { capability: 'local/rating', source: 'test' } }];
  window.watane = { call: async (name: string) => name === 'api.drafts' ? { ok: drafts } : name === 'owner.access' ? { ok: [{ identity: 'local/rating', 'declared-reads': [], 'declared-writes': ['local/rating#score'], 'approved-reads': [], 'approved-writes': ['local/rating#score'] }] } : name === 'owner.self-state-access' ? { ok: ['local/rating'] } : { ok: [] }, on: () => {} } as never;
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const primaries = () => Array.from(host.querySelectorAll<HTMLButtonElement>('button.pri')).map(button => button.textContent);
  await vi.waitFor(() => expect(host.querySelector('#draft-list li')).not.toBeNull());
  expect(primaries()).toEqual(['Confirm']);
  drafts = [];
  button('Load space').click();
  await vi.waitFor(() => expect(host.querySelector('#draft-list li')).toBeNull());
  expect(primaries()).toEqual(['Load space']);
  dispose();
});

test('ac3_empty_edited_value_cannot_be_confirmed', async () => {
  const calls: string[] = [];
  window.watane = { call: async name => {
    calls.push(name);
    if (name === 'api.drafts') return { ok: [{ id: 'd1', space: 'default', subject: 's:1', kind: 'score', value: [1], basis: 'opinion', author: 'self', voice: '', prov: { capability: 'local/rater', source: 'test' } }] };
    if (name === 'owner.draft-dates') return { ok: [{ id: 'd1', 'drafted-at': null, 'replaces-self': false }] };
    return { ok: [] };
  }, on: () => {} };
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  await vi.waitFor(() => expect(button('Confirm')?.disabled).toBe(false));
  const value = host.querySelector('textarea') as HTMLTextAreaElement;
  value.value = ''; value.dispatchEvent(new Event('input', { bubbles: true }));
  button('Confirm').click();
  await vi.waitFor(() => expect(host.querySelector('[role="alert"]')?.textContent).toMatch(/hex digits/i));
  expect(calls).not.toContain('owner.confirm');
  dispose();
});
