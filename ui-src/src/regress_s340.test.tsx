/** S340 (#88, #81): the owner list's names, feedback and keyboard points, and ids that wrap between their parts, owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { render } from 'solid-js/web';
import App from './App';

afterEach(() => { document.body.replaceChildren(); vi.restoreAllMocks(); history.replaceState(null, '', '/'); });

type Row = { id: string; subject?: string; kind?: string; voice?: string; value?: number[]; prov?: { capability: string; source: string } };
const attitude = (row: Row, i: number) => ({ space: 'default', subject: `s:${row.id}`, kind: 'rating#score', author: 'self', voice: 'self', basis: 'opinion', value: [i], seq: i, state: 'stated', prov: { capability: 'rating', source: 'test' }, ...row });
const access = (kinds: string[]) => ({ ok: [{ identity: 'rating', 'declared-reads': kinds, 'declared-writes': [], 'approved-reads': kinds, 'approved-writes': [] }] });

/** A host stub over a mutable row list; `retract` decides what `owner.retract` does. */
function mount(rows: Row[], options: { kinds?: string[]; retract?: (id: string) => Promise<{ ok: null } | { err: string }>; drafts?: object[] } = {}) {
  let listener: ((event: { type: string }) => void) | undefined;
  const retracts: string[] = [];
  window.watane = { call: async (name, args) => {
    if (name === 'api.drafts') return { ok: options.drafts ?? [] };
    if (name === 'api.roles') return { ok: [] };
    if (name === 'owner.access') return access(options.kinds ?? ['rating#score']);
    if (name === 'api.current') return { ok: rows.map(attitude) };
    if (name === 'api.get') return { ok: { title: (args as { id: string }).id } };
    if (name === 'owner.retract') {
      const id = (args as { id: string }).id;
      retracts.push(id);
      if (options.retract) return options.retract(id);
      rows.splice(rows.findIndex(row => row.id === id), 1);
      setTimeout(() => listener?.({ type: 'changed' }), 0);
      return { ok: null };
    }
    return { ok: [] };
  }, on: handler => { listener = handler; } } as typeof window.watane;
  Element.prototype.scrollIntoView = function () {};
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <App />, host);
  const controls = () => Array.from(host.querySelectorAll<HTMLButtonElement>('.attitude-list button[data-focus]'));
  return { host, dispose, controls, keys: () => controls().map(button => button.dataset.focus), retracts, emit: () => listener?.({ type: 'changed' }) };
}
const settle = (ms = 50) => new Promise(resolve => setTimeout(resolve, ms));

test('regress_S340_R5_1 F-ATT-2 Retract names keep the kind namespace when two short labels collide', async () => {
  history.replaceState(null, '', '?space=default');
  const S = 'local/rating#rating.item:1';
  const { dispose, controls } = mount([
    { id: 'a:3', subject: S, kind: 'local/rating#rating.score', prov: { capability: 'local/rating', source: 'agent-assisted:a:2' } },
    { id: 'a:5', subject: S, kind: 'local/evil#rating.score', prov: { capability: 'local/evil', source: 'agent-assisted:a:4' } },
    { id: 'a:6', subject: S, kind: 'local/rating#rating.todo' },
  ], { kinds: ['local/rating#rating.score', 'local/evil#rating.score', 'local/rating#rating.todo'] });
  await vi.waitFor(() => expect(controls().length).toBe(3));
  const names = controls().map(button => button.getAttribute('aria-label') ?? '');
  expect(names[0]).not.toBe(names[1]);
  expect(names[0]).toContain('local/rating#rating.score');
  expect(names[1]).toContain('local/evil#rating.score');
  expect(names[2]).toMatch(/^Retract rating\.todo for /); // a kind with no look-alike keeps its short label
  dispose();
});

test('regress_S340_P5_3 a card states its value base', async () => {
  history.replaceState(null, '', '?space=default');
  const { host, dispose, controls } = mount([{ id: 'a:1', value: [10, 16] }]);
  await vi.waitFor(() => expect(controls().length).toBe(1));
  expect(host.querySelector('.attitude-list')?.textContent).toContain('Value (bytes) 10 16');
  dispose();
});

test('regress_S340_P3_1 Retract focuses the next row, else the previous one, and stays on failure', async () => {
  history.replaceState(null, '', '?space=default');
  const rows: Row[] = [{ id: 'a:2' }, { id: 'a:3' }, { id: 'a:4' }];
  let fail = false;
  let emit = () => {};
  const mounted = mount(rows, { retract: async id => {
    if (fail) { rows.unshift({ id: 'a:1' }); emit(); await settle(); return { err: 'attitude_missing' }; }
    rows.splice(rows.findIndex(row => row.id === id), 1);
    setTimeout(emit, 0);
    return { ok: null };
  } });
  emit = mounted.emit;
  const { controls, keys, dispose } = mounted;
  await vi.waitFor(() => expect(keys()).toEqual(['retract:a:2', 'retract:a:3', 'retract:a:4']));
  controls()[1].focus(); controls()[1].click();
  await vi.waitFor(() => expect(keys()).toEqual(['retract:a:2', 'retract:a:4']));
  await settle();
  expect(document.activeElement?.getAttribute('data-focus')).toBe('retract:a:4');
  controls()[1].click();
  await vi.waitFor(() => expect(keys()).toEqual(['retract:a:2']));
  await settle();
  expect(document.activeElement?.getAttribute('data-focus')).toBe('retract:a:2');
  fail = true;
  const pressed = controls()[0];
  pressed.focus(); pressed.click();
  await vi.waitFor(() => expect(mounted.host.querySelector('.list-feedback[role="alert"]')).not.toBeNull());
  await settle(0);
  expect(keys()).toEqual(['retract:a:1', 'retract:a:2']);
  expect(document.activeElement).toBe(pressed);
  dispose();
});

test('regress_S340_P3_2 Retract feedback sits beside the list in plain words', async () => {
  history.replaceState(null, '', '?space=default');
  let fail = false;
  const rows: Row[] = [{ id: 'a:1' }, { id: 'a:2' }];
  const { host, dispose, controls } = mount(rows, { retract: async id => {
    if (fail) return { err: 'attitude_missing' };
    rows.splice(rows.findIndex(row => row.id === id), 1);
    return { ok: null };
  } });
  await vi.waitFor(() => expect(controls().length).toBe(2));
  controls()[0].click();
  await vi.waitFor(() => expect(controls().length).toBe(1));
  const list = host.querySelector('.attitude-list')!;
  const status = host.querySelector('.list-feedback[role="status"]');
  expect(status?.textContent).toBe('Attitude retracted.');
  // Beside the list: after the attitudes heading, before the cards; not in the page's top status line.
  expect(host.querySelector('#attitudes-title')!.compareDocumentPosition(status!) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  expect(status!.compareDocumentPosition(list) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
  fail = true;
  controls()[0].click();
  await vi.waitFor(() => expect(host.querySelector('.list-feedback[role="alert"]')).not.toBeNull());
  const alert = host.querySelector('.list-feedback[role="alert"]')!.textContent ?? '';
  expect(alert).toContain('That attitude is no longer current');
  expect(alert).not.toContain('attitude missing');
  expect(alert).not.toContain('attitude_missing');
  expect(host.querySelector('.list-feedback[role="status"]')).toBeNull();
  dispose();
});

test('regress_S340_P2_5 retracting the linked attitude says "You retracted it." and the not-found note scrolls in with its heading', async () => {
  history.replaceState(null, '', '?space=default&subject=s%3Aa%3A1&kind=rating%23score');
  const scrolled: Element[] = [];
  const rows: Row[] = [{ id: 'a:1' }, { id: 'a:2' }];
  const { host, dispose, controls } = mount(rows, { retract: async id => { rows.splice(rows.findIndex(row => row.id === id), 1); return { ok: null }; } });
  Element.prototype.scrollIntoView = function (this: Element) { scrolled.push(this); };
  await vi.waitFor(() => expect(host.querySelector('.linked-attitude')).not.toBeNull());
  host.querySelector<HTMLButtonElement>('.linked-attitude button[data-focus]')!.click();
  await vi.waitFor(() => expect(controls().length).toBe(1));
  expect(host.querySelector('#attitude-target-note')?.textContent).toBe('You retracted it.');
  expect(host.querySelector('.list-feedback[role="status"]')).toBeNull();
  dispose();
  document.body.replaceChildren(); scrolled.length = 0;
  history.replaceState(null, '', '?space=default&subject=s%3A9&kind=rating%23score');
  const missing = mount([{ id: 'a:1' }]);
  Element.prototype.scrollIntoView = function (this: Element) { scrolled.push(this); };
  await vi.waitFor(() => expect(missing.host.querySelector('#attitude-target-note')).not.toBeNull());
  await vi.waitFor(() => expect(scrolled).toContain(missing.host.querySelector('#attitudes-head')));
  expect(missing.host.querySelector('#attitudes-head')!.contains(missing.host.querySelector('#attitudes-title'))).toBe(true);
  missing.dispose();
});

test('regress_S340_P3_3 sort is a toggle with aria-pressed', async () => {
  history.replaceState(null, '', '?space=default');
  const { host, dispose, controls } = mount([{ id: 'a:1' }]);
  await vi.waitFor(() => expect(controls().length).toBe(1));
  const sort = Array.from(host.querySelectorAll('button')).find(button => button.textContent?.startsWith('Sort by author'))!;
  expect(sort.getAttribute('aria-pressed')).toBe('false');
  sort.click();
  expect(sort.getAttribute('aria-pressed')).toBe('true');
  dispose();
});

test('regress_S340_P3_3 a link that names only a subject or only a kind says so in one line', async () => {
  for (const query of ['?space=default&subject=s%3Aa%3A1', '?space=default&kind=rating%23score']) {
    history.replaceState(null, '', query);
    const { host, dispose } = mount([{ id: 'a:1' }]);
    await vi.waitFor(() => expect(host.querySelector('#attitude-target-note')?.textContent).toBe('The link names only a subject or only a kind, so no attitude is highlighted.'));
    expect(host.querySelector('.linked-attitude')).toBeNull();
    dispose(); document.body.replaceChildren();
  }
});

test('regress_S340_P3_3 a linked card takes focus on load, so its Retract is the next Tab stop', async () => {
  history.replaceState(null, '', '?space=default&subject=s%3Aa%3A2&kind=rating%23score');
  const { host, dispose } = mount([{ id: 'a:1' }, { id: 'a:2' }]);
  await vi.waitFor(() => expect(document.activeElement).toBe(host.querySelector('.linked-attitude article')));
  dispose();
});

test('regress_S340_P3_3 a key press right after focus moves to the next Retract is ignored', async () => {
  history.replaceState(null, '', '?space=default');
  const { dispose, controls, keys } = mount([{ id: 'a:1' }, { id: 'a:2' }, { id: 'a:3' }]);
  await vi.waitFor(() => expect(controls().length).toBe(3));
  controls()[0].focus(); controls()[0].click();
  await vi.waitFor(() => expect(document.activeElement?.getAttribute('data-focus')).toBe('retract:a:2'));
  const quick = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true });
  document.activeElement!.dispatchEvent(quick);
  expect(quick.defaultPrevented).toBe(true); // the second press of a fast double Enter does not activate
  await settle(350);
  const later = new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true });
  document.activeElement!.dispatchEvent(later);
  expect(later.defaultPrevented).toBe(false);
  expect(keys()).toEqual(['retract:a:2', 'retract:a:3']);
  dispose();
});

test('regress_S340_P3_3 focus follows a focused attitude that is replaced from outside', async () => {
  history.replaceState(null, '', '?space=default');
  const rows: Row[] = [{ id: 'a:1' }, { id: 'a:2', subject: 's:x' }, { id: 'a:3' }];
  const { dispose, controls, keys, emit } = mount(rows);
  await vi.waitFor(() => expect(controls().length).toBe(3));
  controls()[1].focus();
  rows.splice(1, 1); rows.push({ id: 'a:9', subject: 's:x' }); // a capability restates the same subject and kind
  emit();
  await vi.waitFor(() => expect(keys()).toEqual(['retract:a:1', 'retract:a:3', 'retract:a:9']));
  await settle();
  expect(document.activeElement?.getAttribute('data-focus')).toBe('retract:a:9');
  dispose();
});

test('regress_S340_81 ids wrap only after ":", "/" and "#"', async () => {
  history.replaceState(null, '', '?space=default');
  const id = 'local/attitudes-consumer#rating.item:12';
  const draft = { id: 'd:1', space: 'default', subject: id, kind: 'rating#score', value: [1], basis: 'opinion', author: 'self', voice: 'agent:rating/r/p', prov: { capability: 'rating', source: 't' } };
  const { host, dispose, controls } = mount([{ id: 'a:1', subject: id }], { drafts: [draft] });
  await vi.waitFor(() => expect(controls().length).toBe(1));
  for (const code of [host.querySelector('.attitude-list article > p:not(.author-line) code')!, host.querySelector('#draft-list dd code')!]) {
    expect(code.textContent).toBe(id);
    expect(code.querySelectorAll('wbr').length).toBe(3);
    expect(Array.from(code.querySelectorAll('wbr')).map(wbr => wbr.previousSibling?.textContent?.at(-1))).toEqual(['/', '#', ':']);
  }
  (host.querySelector('[data-node="cap:rating"]') as HTMLButtonElement).click();
  await vi.waitFor(() => expect(host.querySelector('.node-detail h3')).not.toBeNull());
  expect(host.querySelector('.node-detail h3')!.textContent).toBe('rating');
  dispose();
});

test('regress_S340_P1_1 retracting one of two linked rows reads "You retracted it."', async () => {
  history.replaceState(null, '', '?space=default&subject=s%3Ax&kind=rating%23score');
  const rows: Row[] = [{ id: 'a:1', subject: 's:x' }, { id: 'a:2', subject: 's:x', voice: 'agent:rating' }, { id: 'a:3' }];
  const { host, dispose, controls } = mount(rows);
  await vi.waitFor(() => expect(controls().length).toBe(3));
  controls()[0].click();
  await vi.waitFor(() => expect(host.querySelector('.list-feedback')?.textContent).toBe('You retracted it.'));
  expect(host.textContent).not.toContain('Attitude retracted.');
  dispose();
});
