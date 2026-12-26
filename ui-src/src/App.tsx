/** Owner draft review and confirmation, the inside view and the attitude list, owned by design/TECHNICAL.md sections 6–7. */
import { createMemo, createSignal, For, onMount, Show } from 'solid-js';
import { createStore, reconcile } from 'solid-js/store';
import { parseValue } from './value';
import SharedSpaces from './SharedSpaces';
import { AggregateValue, AttitudeTable, AuthorVoice, FontCredits, InsideView, Legend, LensSwitch, Provenance, VoiceMark, Worklist, type Flow, type Lens, type WorkItem } from './kit';
import { attitudeRows, lensFilter, lensName, spaceGraph, type Attitude } from './inside';

type Access = { identity: string; "declared-reads": string[]; "declared-writes": string[]; "approved-reads": string[]; "approved-writes": string[] };
type Role = { rowKey: string; identity: string; name: string; profile: string; worklist: string; 'item-kind': string; 'output-kind': string; basis: string; mode: string; enabled: boolean };
type Claim = { item: string; worklist: string; holder: string; expires: number };
type Cassette = { identity: string; space: string; role: string; profile: string; subject: { kind: string; title: string }; answer: number[] };
type Draft = { id: string; space: string; subject: string; kind: string; value: number[]; basis: string; author: string; voice: string; prov: { capability: string; source: string } };
type Result<T> = { ok: T } | { err: string };
type Watane = { call: (name: string, args: unknown) => Promise<Result<unknown>>; on: (handler: (event: { type: string }) => void) => void };
declare global { interface Window { watane: Watane } }

const displayValue = (value: number[]) => value.map(n => n.toString(16).padStart(2, '0')).join(' ');
const displayError = (reason: unknown) => {
  const code = reason instanceof Error ? reason.message : String(reason);
  return ({ not_granted: 'Approve the needed read and write kinds for this space.', not_demo_space: 'Mark this space as a demo before replaying.', role_disabled: 'Enable this role before replaying.', role_missing: 'That role is unavailable. Reload the space.', draft_missing: 'That draft was already handled. Reload the space.', subject_missing: 'That item was not found in this space.', value_too_large: 'The value is too large to replay.', invalid_space: 'Enter a valid space name.', not_declared: 'This capability must declare its kinds first.', owner_only: 'Only the owner page can perform this action.', corrupt_store: 'Stored attitudes could not be read.', live_attitudes_present: 'This space already has live attitudes; use a separate demo space.' } as Record<string, string>)[code] ?? code.replaceAll('_', ' ');
};
const labelKind = (kind: string) => kind.includes('#') ? kind.split('#').at(-1) ?? kind : kind;
/** A kind's short label, or the full kind when another kind shown beside it has the same short label (#88 R5.1). */
const distinctKind = (kind: string, kinds: string[]) => kinds.some(other => other !== kind && labelKind(other) === labelKind(kind)) ? kind : labelKind(kind);
/** An id with a line-break opportunity after each `:`, `/` and `#`, so it wraps between its parts (#81). */
const Breakable = (props: { id: string }) => <>{props.id.split(/(?<=[:/#])/).map((part, index) => <>{index ? <wbr /> : null}<span class="id-part">{part}</span></>)}</>;
const retractError = (reason: unknown) => reason instanceof Error && reason.message === 'attitude_missing' ? 'That attitude is no longer current: it was retracted or replaced. The list shows what is current now.' : displayError(reason);
const labelRoleKind = (kind: string, identity: string) => kind.startsWith(`${identity}#`) ? labelKind(kind) : kind;
const roleName = (voice: string) => { const parts = voice.startsWith('agent:') ? voice.slice(6).split('/') : []; return parts.length >= 4 ? parts[2] : ''; };
const judgeLabel = (voice: string) => { const parts = voice.startsWith('agent:') ? voice.slice(6).split('/') : []; return parts.length === 6 && parts[4] === 'judge' ? parts[5] : ''; };



export default function App() {
  const linkParams = new URLSearchParams(window.location.search);
  const linkedSpace = linkParams.get('space')?.trim();
  const linkedSubject = linkParams.get('subject');
  const linkedKind = linkParams.get('kind');
  const linkedAttitude = linkedSubject !== null && linkedKind !== null;
  const linkIncomplete = (linkedSubject !== null) !== (linkedKind !== null);
  const invalidLinkedSpace = !!linkedSpace && /[\p{Cc}\p{Cf}]/u.test(linkedSpace);
  let linkedLoadPending = !!linkedSpace && !invalidLinkedSpace;
  let fallbackScrollPending = invalidLinkedSpace;
  let foregroundRefresh: Promise<void> | null = null;
  let backgroundWaiting = false;
  let listSpace: string | null = null;
  const [space, setSpace] = createSignal(linkedSpace && !invalidLinkedSpace ? linkedSpace : 'default');
  const [linkNote, setLinkNote] = createSignal(invalidLinkedSpace ? 'Linked space could not be opened. Showing default instead.' : '');
  const [loadedSpace, setLoadedSpace] = createSignal<string | null>(null);
  const [drafts, setDrafts] = createStore<Draft[]>([]);
  const [access, setAccess] = createStore<Access[]>([]);
  const [selfStateAccess, setSelfStateAccess] = createSignal<string[]>([]);
  const [roles, setRoles] = createStore<Role[]>([]);
  const [rolesError, setRolesError] = createSignal('');
  const [claims, setClaims] = createSignal<Claim[]>([]);
  const [claimsError, setClaimsError] = createSignal('');
  const restoreFocus = (button: HTMLButtonElement) => queueMicrotask(() => {
    const key = button.dataset.focus;
    const current = key ? Array.from(document.querySelectorAll<HTMLButtonElement>('button[data-focus]')).find(row => row.dataset.focus === key) : null;
    const card = key?.endsWith(':allow-self') ? Array.from(document.querySelectorAll<HTMLButtonElement>('button[data-focus]')).find(row => row.dataset.focus === key.replace(/:allow-self$/, ':approve')) : null;
    (current ?? card ?? (button.isConnected ? button : document.querySelector<HTMLInputElement>('#space')))?.focus();
  });
  const focusAfterDraft = (button: HTMLButtonElement, position: number) => queueMicrotask(() => {
    if (button.isConnected) { button.focus(); return; }
    const cards = Array.from(document.querySelectorAll<HTMLElement>('#draft-list > li'));
    const card = cards[Math.min(position, cards.length - 1)];
    (card?.querySelector<HTMLElement>('button:not([disabled])') ?? card?.querySelector<HTMLElement>('textarea') ?? document.getElementById('drafts'))?.focus();
  });
  const [selected, setSelected] = createSignal<Record<string, { reads: string[]; writes: string[] }>>({});
  const [edits, setEdits] = createSignal<Record<string, string>>({});
  const [editSources, setEditSources] = createSignal<Record<string, string>>({});
  const [changedEdits, setChangedEdits] = createSignal<Record<string, string>>({});
  const [error, setError] = createSignal('');
  const [busy, setBusy] = createSignal(false);
  const [pressed, setPressed] = createSignal('');
  // The pressed button stays enabled (aria-disabled) so it keeps focus while its action runs; the others are disabled.
  const start = (button: HTMLButtonElement) => { setPressed(button.dataset.focus ?? ''); setBusy(true); };
  const blocked = (key: string, other: boolean) => busy() ? pressed() !== key : other;
  const running = (key: string) => busy() && pressed() === key ? 'true' : undefined;
  const [demoReady, setDemoReady] = createSignal(false);
  const [cassetteFile, setCassetteFile] = createSignal<File | null>(null);
  const [demoItem, setDemoItem] = createSignal('');
  const demoRole = createMemo(() => roles.find(role => role.enabled && demoItem().trim().startsWith(`${role['item-kind']}:`)));
  // S394 (#104 P1.2): hint only when a listed role has the typed id's kind but none of them is enabled.
  const demoHint = createMemo(() => { const item = demoItem().trim(); return !!item && !demoRole() && roles.some(role => item.startsWith(`${role['item-kind']}:`)); });
  const demoWork = createMemo<WorkItem[]>(() => {
    const item = demoItem().trim(); const role = demoRole();
    if (!role || !item || loadedSpace() !== space()) return [];
    const claim = claims().find(row => row.item === item);
    return [{ id: item, subject: item, need: 'Review', reason: `Demo item for ${role.name}`, priority: 1, claim: claim ? { expires: claim.expires } : undefined }];
  });
  const [replayStatus, setReplayStatus] = createSignal('');
  const [actionStatus, setActionStatus] = createSignal('');
  const reportError = (reason: unknown) => { setActionStatus(''); setError(displayError(reason)); };
  // Inside view and attitude list (TECHNICAL 6, "Inside view"): current stated attitudes of every declared kind, under one lens.
  const [lens, setLens] = createSignal<Lens>({ voices: 'both', basis: 'both' });
  const [sortAttitudes, setSortAttitudes] = createSignal(false);
  const [attitudes, setAttitudes] = createSignal<Attitude[]>([]);
  const [titles, setTitles] = createSignal<Record<string, string>>({});
  const [insideError, setInsideError] = createSignal('');
  const [targetNote, setTargetNote] = createSignal('');
  const [listStatus, setListStatus] = createSignal('');
  const [listError, setListError] = createSignal('');
  let targetScrollPending = linkedAttitude || linkIncomplete;
  // When focus last moved to a Retract by itself: a key press that lands within KEY_GUARD_MS of it is ignored (#88 P3.3).
  let retractFocusMovedAt = -Infinity;
  const KEY_GUARD_MS = 300;
  const guardRetractKey = (event: KeyboardEvent) => {
    if ((event.key === 'Enter' || event.key === ' ') && performance.now() - retractFocusMovedAt < KEY_GUARD_MS) event.preventDefault();
  };
  const moveRetractFocus = (target: HTMLElement | null | undefined) => {
    if (!target) return;
    target.focus();
    if (target.dataset.focus) retractFocusMovedAt = performance.now();
  };
  const shownKinds = createMemo(() => [...new Set(attitudes().map(row => row.kind))]);
  const kindName = (kind: string) => distinctKind(kind, shownKinds());
  const [picked, setPicked] = createSignal<string>();
  const [flows, setFlows] = createSignal<Flow[]>([]);
  let attitudesSpace: string | null = null;
  let lastValues: Record<string, number> = {};
  const graph = createMemo(() => {
    const next = spaceGraph(attitudes(), lens(), lastValues);
    lastValues = Object.fromEntries(next.nodes.map(node => [node.id, node.value ?? 0]));
    return next;
  });
  const pickedNode = () => graph().nodes.find(node => node.id === picked());
  const loadInside = async (target: string, rows: Access[]) => {
    try {
      const kinds = [...new Set(rows.flatMap(row => [...row['declared-reads'], ...row['declared-writes']]))];
      const result = kinds.length ? await window.watane.call('api.current', { space: target, kinds, subjects: null }) : { ok: [] };
      if ('err' in result) throw new Error(result.err);
      const current = Array.isArray(result.ok) ? result.ok as Attitude[] : [];
      const attributionRows: { id: string; 'stated-by': string; 'named-mod': string | null }[] = [];
      for (let start = 0; start < current.length; start += 1024) {
        try {
          const result = await window.watane.call('api.attributions', { space: target, ids: current.slice(start, start + 1024).map(row => row.id) });
          if ('ok' in result && Array.isArray(result.ok)) attributionRows.push(...result.ok as typeof attributionRows);
        } catch { /* The current statements remain readable when attribution is unavailable. */ }
      }
      const attribution = new Map(attributionRows.map(row => [row.id, row]));
      const incoming = current.map(row => ({ ...row, namedMod: attribution.get(row.id)?.['named-mod'] ?? null }));
      const known = { ...(attitudesSpace === target ? titles() : {}) };
      for (const subject of new Set(incoming.map(row => row.subject))) {
        if (known[subject] !== undefined) continue;
        // A failed read is reported (catch below); only a subject without a stored title shows its id.
        const found = await window.watane.call('api.get', { id: subject });
        if ('err' in found) throw new Error(found.err);
        const title = found.ok && typeof (found.ok as { title?: unknown }).title === 'string' ? (found.ok as { title: string }).title : '';
        known[subject] = title || subject;
      }
      if (space() !== target) return;
      if (attitudesSpace !== target) { setFlows([]); setPicked(undefined); lastValues = {}; }
      else {
        const before = new Set(attitudes().map(row => row.id));
        const arriving = incoming.filter(row => !before.has(row.id)).map(row => ({ key: row.id, from: row.kind, to: `kind:${row.kind}` }));
        if (arriving.length) setFlows(current => [...current, ...arriving].slice(-64));
      }
      attitudesSpace = target;
      setTitles(known);
      // Current attitude ids are immutable log entries. Preserve row objects so a
      // changed-event refresh does not replace focused controls for surviving rows.
      const byId = new Map(attitudes().map(row => [row.id, row]));
      // A focused Retract whose attitude is replaced from outside hands focus to its replacement (same subject, kind and voice),
      // else to the control now at its place, else to the heading (#88 P3.3).
      const focused = document.activeElement instanceof HTMLButtonElement && document.activeElement.closest('.attitude-list') ? document.activeElement : null;
      const focusedRow = focused ? attitudes().find(row => `retract:${row.id}` === focused.dataset.focus) : undefined;
      const focusedAt = focused ? Array.from(document.querySelectorAll<HTMLButtonElement>('.attitude-list button[data-focus]')).indexOf(focused) : -1;
      setAttitudes(incoming.map(row => byId.get(row.id) ?? row));
      setInsideError('');
      if (focused && focusedRow && !incoming.some(row => row.id === focusedRow.id) && !busy()) queueMicrotask(() => {
        if (focused.isConnected) return;
        const heir = incoming.find(row => row.subject === focusedRow.subject && row.kind === focusedRow.kind && row.voice === focusedRow.voice);
        const controls = Array.from(document.querySelectorAll<HTMLButtonElement>('.attitude-list button[data-focus]'));
        const target = (heir ? controls.find(button => button.dataset.focus === `retract:${heir.id}`) : undefined) ?? controls[Math.min(focusedAt, controls.length - 1)];
        (target ?? document.getElementById('attitudes-title'))?.focus();
      });
      if (targetScrollPending) {
        const match = linkedAttitude ? incoming.find(row => row.subject === linkedSubject && row.kind === linkedKind) : undefined;
        setTargetNote(match ? '' : linkedAttitude ? 'That attitude was not found or has been retracted.' : 'The link names only a subject or only a kind, so no attitude is highlighted.');
        queueMicrotask(() => {
          // The linked card scrolls into view and takes focus, so its Retract is the next Tab stop (one stray Enter
          // retracts nothing); a note scrolls in with its heading (#88 P2.5, P3.3).
          if (!match) { document.getElementById('attitudes-head')?.scrollIntoView?.(); return; }
          const card = document.getElementById(`attitude-${match.id}`);
          card?.scrollIntoView?.();
          card?.querySelector<HTMLElement>('article')?.focus({ preventScroll: true });
        });
        targetScrollPending = false;
      }
    } catch (reason) {
      if (space() === target) setInsideError(`Attitudes could not be loaded: ${displayError(reason)}`);
    }
  };

  const refresh = (background = false): Promise<void> => {
    if (background && foregroundRefresh) {
      backgroundWaiting = true;
      return foregroundRefresh;
    }
    const run = async () => {
    const target = space().trim();
    const openingLinked = linkedLoadPending && !background && target === linkedSpace;
    if (openingLinked) linkedLoadPending = false;
    try {
      if (!background) setActionStatus('');
      if (!target) { reportError('Enter a space name.'); return; }
      if (!background && target === loadedSpace()) {
        const flagged = Object.keys(changedEdits());
        if (flagged.length) {
          setEdits(current => Object.fromEntries(Object.entries(current).filter(([id]) => !flagged.includes(id))));
          setEditSources(current => Object.fromEntries(Object.entries(current).filter(([id]) => !flagged.includes(id))));
          setChangedEdits({});
        }
      }
      if (!background && loadedSpace() && target !== loadedSpace()) {
        setEdits({});
        setEditSources({});
        setChangedEdits({});
      }
      setSpace(target);
      if (!background) setLoadedSpace(null);
      const result = await window.watane.call('api.drafts', { space: target });
      if ('err' in result) throw new Error(result.err);
      const incoming = result.ok as Draft[];
      if (listSpace !== target) {
        // Edits belong to the space whose list is shown; typing during or after a failed Load of another space must not follow.
        setEdits({});
        setEditSources({});
        setChangedEdits({});
      }
      const nextChanged = { ...changedEdits() };
      for (const [id, source] of Object.entries(editSources())) {
        const row = incoming.find(draft => draft.id === id);
        if (!row) nextChanged[id] = 'This draft was handled elsewhere. Your edit remains here; reload to review current drafts.';
        else if (JSON.stringify(row) !== source) nextChanged[id] = 'This draft changed elsewhere. Review it before confirming.';
      }
      setChangedEdits(nextChanged);
      const nextDrafts = [...incoming];
      drafts.forEach((draft, index) => {
        if (editSources()[draft.id] && !incoming.some(row => row.id === draft.id)) nextDrafts.splice(Math.min(index, nextDrafts.length), 0, draft);
      });
      setDrafts(reconcile(nextDrafts, { key: 'id' }));
      listSpace = target;
      const permissions = await window.watane.call('owner.access', { space: target });
      if ('err' in permissions) throw new Error(permissions.err);
      const rows = permissions.ok as Access[];
      setAccess(reconcile(rows, { key: 'identity' }));
      const selfState = await window.watane.call('owner.self-state-access', { space: target });
      if ('err' in selfState) throw new Error(selfState.err);
      setSelfStateAccess(Array.isArray(selfState.ok) ? selfState.ok as string[] : []);
      setRolesError('');
      try {
        const availableRoles = await window.watane.call('api.roles', { space: target });
        if ('err' in availableRoles) throw new Error(availableRoles.err);
        const rows = Array.isArray(availableRoles.ok) ? availableRoles.ok as Role[] : [];
        setRoles(reconcile(rows.map(row => ({ ...row, rowKey: JSON.stringify([row.identity, row.name, row.profile]) })), { key: 'rowKey' }));
      } catch (reason) { setRoles(reconcile([])); setRolesError(`Agent roles could not be loaded: ${displayError(reason)}`); }
      try {
        const active = await window.watane.call('api.claims', { space: target });
        if ('err' in active) throw new Error(active.err);
        setClaims(Array.isArray(active.ok) ? active.ok as Claim[] : []);
        setClaimsError('');
      } catch (reason) { setClaims([]); setClaimsError(`Claims could not be loaded: ${displayError(reason)}`); }
      setSelected(Object.fromEntries(rows.map(row => [row.identity, { reads: row['approved-reads'], writes: row['approved-writes'] }])));
      setLoadedSpace(target);
      setDemoReady(localStorage.getItem(`attitudes-demo:${target}`) === 'true');
      setError('');
      if (!background && !fallbackScrollPending) setLinkNote('');
      if (openingLinked && incoming.length === 0) {
        const kinds = [...new Set(rows.flatMap(row => [...row['declared-reads'], ...row['declared-writes']]))];
        const past = kinds.length ? await window.watane.call('api.history', { space: target, kinds, subjects: null }) : { ok: [] };
        if ('ok' in past && Array.isArray(past.ok) && past.ok.length === 0 && space() === target) setLinkNote(`Space ${target} has no drafts or attitudes yet. If you followed a link, check the space name in it.`);
      }
      await loadInside(target, rows);
      if ((openingLinked || fallbackScrollPending) && window.location.hash === '#drafts') queueMicrotask(() => document.getElementById('drafts')?.scrollIntoView?.());
      fallbackScrollPending = false;
    } catch (reason) {
      if (openingLinked && target !== 'default') {
        setLinkNote(`Space ${linkedSpace} could not be opened. Showing default instead.`);
        setSpace('default');
        fallbackScrollPending = true;
        await refresh();
      } else reportError(reason);
    }
    };
    if (background) return run();
    const pending = Promise.resolve().then(run);
    foregroundRefresh = pending;
    void pending.finally(() => {
      if (foregroundRefresh !== pending) return;
      foregroundRefresh = null;
      if (backgroundWaiting) {
        backgroundWaiting = false;
        void refresh(true);
      }
    });
    return pending;
  };
  const decide = async (id: string, action: 'confirm' | 'drop', button: HTMLButtonElement) => {
    if (busy()) return;
    const target = loadedSpace();
    if (!target || target !== space()) return;
    const position = drafts.findIndex(draft => draft.id === id);
    if (action === 'confirm' && changedEdits()[id]) { reportError('This draft changed elsewhere. Load the space before confirming.'); return; }
    const edit = edits()[id];
    const value = edit === undefined ? null : parseValue(edit);
    if (action === 'confirm' && edit !== undefined && (value === null || value.length === 0)) { reportError('Enter bytes as two hex digits separated by spaces.'); return; }
    start(button);
    try {
      const result = await window.watane.call('owner.confirm', { space: target, decisions: [{ id, action, value: action === 'confirm' ? value : null }] });
      const gone = action === 'drop' && 'err' in result && result.err === 'draft_missing';
      if ('err' in result && !gone) throw new Error(result.err);
      setEdits(current => { const next = { ...current }; delete next[id]; return next; });
      setEditSources(current => { const next = { ...current }; delete next[id]; return next; });
      setChangedEdits(current => { const next = { ...current }; delete next[id]; return next; });
      await refresh();
      setActionStatus(gone ? 'That draft was already handled elsewhere; it is no longer listed.' : action === 'confirm' ? 'Draft confirmed.' : 'Draft dropped.');
    } catch (reason) { reportError(reason); }
    finally { setBusy(false); focusAfterDraft(button, position); }
  };
  const retractAttitude = async (row: Attitude, button: HTMLButtonElement) => {
    if (busy() || loadedSpace() !== space()) return;
    const displayed = Array.from(document.querySelectorAll<HTMLButtonElement>('.attitude-list button[data-focus]'));
    const position = displayed.indexOf(button);
    let succeeded = false;
    start(button);
    setListStatus(''); setListError('');
    try {
      const result = await window.watane.call('owner.retract', { space: row.space, id: row.id });
      if ('err' in result) throw new Error(result.err);
      await refresh();
      const linkedRow = linkedAttitude && row.subject === linkedSubject && row.kind === linkedKind;
      const linkedGone = linkedRow && !attitudes().some(other => other.subject === linkedSubject && other.kind === linkedKind);
      if (linkedGone) setTargetNote('You retracted it.');
      setListStatus(linkedGone ? '' : linkedRow ? 'You retracted it.' : 'Attitude retracted.');
      succeeded = true;
    } catch (reason) { setListError(retractError(reason)); }
    finally {
      setBusy(false);
      queueMicrotask(() => {
        if (!succeeded) { button.focus(); return; }
        const controls = Array.from(document.querySelectorAll<HTMLButtonElement>('.attitude-list button[data-focus]'));
        moveRetractFocus(controls[Math.min(position, controls.length - 1)] ?? document.getElementById('attitudes-title'));
      });
    }
  };
  const toggle = (identity: string, operation: 'reads' | 'writes', kind: string) => {
    const current = selected()[identity] ?? { reads: [], writes: [] };
    const values = current[operation].includes(kind) ? current[operation].filter(value => value !== kind) : [...current[operation], kind];
    setSelected({ ...selected(), [identity]: { ...current, [operation]: values } });
  };
  const changeAccess = async (identity: string, action: 'approve' | 'approve-all' | 'allow-self' | 'withdraw' | 'remove', button: HTMLButtonElement) => {
    if (busy()) return;
    const target = loadedSpace();
    if (!target || target !== space()) return;
    if (action === 'remove' && !window.confirm(`Remove ${identity}'s declaration and approvals in every space?`)) return;
    start(button);
    try {
      // S394: "Approve all requested" grants exactly the declared kinds this card shows, in one call.
      const shown = access.find(row => row.identity === identity);
      const choices = action === 'approve-all' ? { reads: shown?.['declared-reads'] ?? [], writes: shown?.['declared-writes'] ?? [] } : selected()[identity] ?? { reads: [], writes: [] };
      const result = action === 'remove'
        ? await window.watane.call('owner.remove', { identity })
        : action === 'withdraw'
          ? await window.watane.call('owner.withdraw', { space: target, identity })
          : action === 'allow-self'
            ? await window.watane.call('owner.allow-self-state', { space: target, identity })
          : await window.watane.call('owner.approve', { space: target, identity, reads: choices.reads, writes: choices.writes });
      if ('err' in result) throw new Error(result.err);
      await refresh();
      setActionStatus(action === 'approve-all' ? `Approved all requested access for ${identity} in ${target}.` : action === 'approve' ? `Approved access for ${identity} in ${target}.` : action === 'allow-self' ? `Allowed ${identity} to state as you in ${target}.` : action === 'withdraw' ? `Withdrew access for ${identity} in ${target}.` : `Removed ${identity}.`);
    } catch (reason) { reportError(action === 'withdraw' && reason instanceof Error && reason.message === 'not_granted' ? 'Withdrawal was refused. Reload the space and try again.' : reason); }
    finally { setBusy(false); restoreFocus(button); }
  };
  const changeRole = async (role: Role, button: HTMLButtonElement) => {
    if (busy()) return;
    const target = loadedSpace();
    if (!target || target !== space()) return;
    const enabling = !role.enabled;
    start(button);
    try {
      const result = await window.watane.call('owner.enable-role', { space: target, identity: role.identity, name: role.name, enabled: enabling });
      if ('err' in result) throw new Error(result.err);
      await refresh();
      setActionStatus(enabling ? `Enabled role ${role.name} in ${target}.` : `Disabled role ${role.name} in ${target}.`);
    } catch (reason) { reportError(reason); }
    finally { setBusy(false); restoreFocus(button); }
  };
  const markDemo = async (button: HTMLButtonElement) => {
    if (busy()) return;
    const target = loadedSpace();
    if (!target || target !== space()) return;
    start(button);
    try {
      const enabled = !demoReady();
      const result = await window.watane.call('owner.demo-space', { space: target, enabled });
      if ('err' in result) throw new Error(result.err);
      setDemoReady(enabled);
      localStorage.setItem(`attitudes-demo:${target}`, String(enabled));
      setError('');
      setActionStatus(enabled ? `Marked ${target} as a demo.` : `${target} is no longer a demo.`);
    } catch (reason) { reportError(reason); }
    finally { setBusy(false); restoreFocus(button); }
  };
  const replayCassette = async (button: HTMLButtonElement) => {
    if (busy()) return;
    const target = loadedSpace();
    const file = cassetteFile();
    const item = demoItem().trim();
    if (!target || target !== space() || !demoReady() || !file || !item) return;
    setReplayStatus('');
    start(button);
    try {
      let cassette: Cassette;
      try { cassette = JSON.parse(await file.text()) as Cassette; }
      catch { throw new Error('This file is not a cassette.'); }
      const role = roles.find(row => row.identity === cassette.identity && row.name === cassette.role && row.profile === cassette.profile);
      if (!role || cassette.space !== target || cassette.subject?.kind !== role['item-kind'] || !item.startsWith(`${role['item-kind']}:`)
        || !Array.isArray(cassette.answer) || cassette.answer.length > 4096
        || cassette.answer.some(byte => !Number.isInteger(byte) || byte < 0 || byte > 255)) {
        throw new Error('Cassette does not match this space, role, or subject.');
      }
      const result = await window.watane.call('owner.replay', { space: target, identity: role.identity, name: role.name, item, value: cassette.answer });
      if ('err' in result) throw new Error(result.err);
      setError('');
      setReplayStatus(`Replayed ${item}.`);
    } catch (reason) { reportError(reason); }
    finally { setBusy(false); restoreFocus(button); }
  };
  const takeDemo = async (item: WorkItem) => {
    const target = loadedSpace(); const role = demoRole();
    if (!target || target !== space() || !role || !item.id) throw new Error('Load this space and item before taking it.');
    const result = await window.watane.call('api.claim', { space: target, worklist: role.worklist, item: item.id, ttl: 60000 });
    if ('err' in result) throw new Error(result.err);
    await refresh(true);
  };
  const [sharedChange, setSharedChange] = createSignal(0);
  onMount(() => { void refresh(); window.watane.on(event => { if (event.type === 'changed') { void refresh(true); setSharedChange(value => value + 1); } }); });
  return <main>
    <header><p class="eyebrow">Attitudes / owner review</p><h1>Attitudes</h1><p>Draft proposals count as yours only after you confirm them. A mod you approve to write can state as you at once.</p><Legend /></header>
    <section class="controls"><label for="space">Space</label><input id="space" value={space()} onInput={event => { setSpace(event.currentTarget.value); setDemoReady(false); setReplayStatus(''); setActionStatus(''); }} onKeyDown={event => { if (event.key === 'Enter') void refresh(); }} /><button classList={{ pri: drafts.length === 0 }} onClick={() => void refresh()}>Load space</button></section>
    <SharedSpaces changed={sharedChange()} />
    <Show when={linkNote()}><p role="status">{linkNote()}</p></Show>
    <Show when={loadedSpace() !== space()}><p role="status">Load space before taking action.</p></Show>
    <Show when={error()}><p role="alert" class="error">{error()}</p></Show>
    <Show when={actionStatus()}><p role="status">{actionStatus()}</p></Show>
    <section aria-labelledby="access-title"><h2 id="access-title">Capability access</h2><p>Approval and withdrawal apply only to the space shown above. Removing a declaration revokes its approvals in every space. A declaration gives no access until you approve it.</p>
      <For each={access}>{row => <article><h3>{row.identity}</h3>
        <p class="eyebrow">Read kinds</p><For each={row['declared-reads']}>{kind => <label class="choice"><input type="checkbox" checked={(selected()[row.identity]?.reads ?? []).includes(kind)} onChange={() => toggle(row.identity, 'reads', kind)} />{kind}</label>}</For>
        <p class="eyebrow">Write kinds</p><For each={row['declared-writes']}>{kind => <label class="choice"><input type="checkbox" checked={(selected()[row.identity]?.writes ?? []).includes(kind)} onChange={() => toggle(row.identity, 'writes', kind)} />{kind}</label>}</For>
        <Show when={row['declared-writes'].length > 0 && row['approved-writes'].length === 0}><p class="access-warning">If you approve writing, this mod can also state these as you. They count at once, and Attitudes does not check that you made them.</p></Show>
        <Show when={row['approved-writes'].length > 0 && !selfStateAccess().includes(row.identity)}><p>This mod can draft for you, but not state as you.</p><button disabled={blocked(`access:${row.identity}:allow-self`, loadedSpace() !== space())} aria-disabled={running(`access:${row.identity}:allow-self`)} data-focus={`access:${row.identity}:allow-self`} onClick={event => void changeAccess(row.identity, 'allow-self', event.currentTarget)}>Let it state as you</button></Show>
        <div class="actions"><button disabled={blocked(`access:${row.identity}:approve`, loadedSpace() !== space() || ((selected()[row.identity]?.reads.length ?? 0) + (selected()[row.identity]?.writes.length ?? 0) === 0))} aria-disabled={running(`access:${row.identity}:approve`)} data-focus={`access:${row.identity}:approve`} onClick={(event) => void changeAccess(row.identity, 'approve', event.currentTarget)}>Approve selected</button><button disabled={blocked(`access:${row.identity}:approve-all`, loadedSpace() !== space() || row['declared-reads'].length + row['declared-writes'].length === 0)} aria-disabled={running(`access:${row.identity}:approve-all`)} data-focus={`access:${row.identity}:approve-all`} onClick={(event) => void changeAccess(row.identity, 'approve-all', event.currentTarget)}>Approve all requested</button><button disabled={blocked(`access:${row.identity}:withdraw`, loadedSpace() !== space())} aria-disabled={running(`access:${row.identity}:withdraw`)} data-focus={`access:${row.identity}:withdraw`} onClick={(event) => void changeAccess(row.identity, 'withdraw', event.currentTarget)}>Withdraw</button><button disabled={blocked(`access:${row.identity}:remove`, loadedSpace() !== space())} aria-disabled={running(`access:${row.identity}:remove`)} class="danger" data-focus={`access:${row.identity}:remove`} onClick={(event) => void changeAccess(row.identity, 'remove', event.currentTarget)}>Remove declaration</button></div>
      </article>}</For>
    </section>
    <section aria-labelledby="roles-title"><h2 id="roles-title">Agent roles</h2><Show when={rolesError()}><p role="alert" class="error">{rolesError()}</p></Show><p>Enable a role for this space to allow it to take work and produce its stated or draft output.</p>
      <For each={roles}>{role => <article><h3><VoiceMark voice={`agent:${role.identity}/${role.name}/${role.profile}`} /> {role.name}</h3><p><AuthorVoice author={role.identity} voice={`agent:${role.identity}/${role.name}/${role.profile}`} /></p><p>Worklist: {labelRoleKind(role.worklist, role.identity)} · {labelRoleKind(role['item-kind'], role.identity)} → {labelRoleKind(role['output-kind'], role.identity)} · {role.basis} · {role.mode}</p><button disabled={blocked(`role:${role.identity}:${role.name}:${role.profile}`, loadedSpace() !== space())} aria-disabled={running(`role:${role.identity}:${role.name}:${role.profile}`)} data-focus={`role:${role.identity}:${role.name}:${role.profile}`} onClick={(event) => void changeRole(role, event.currentTarget)}>{role.enabled ? 'Disable role' : 'Enable role'}</button></article>}</For>
    </section>
    <section class="demo-card" aria-labelledby="demo-title"><h2 id="demo-title">Demo replay</h2><p>Use a separate space for demos: recorded answers enter its aggregates. Choose the cassette shipped by a capability and an item it created in this space.</p>
      <div class="demo-controls">
        <div class="demo-field"><label for="cassette">Capability cassette</label><input id="cassette" type="file" accept="application/json,.json" onChange={event => setCassetteFile(event.currentTarget.files?.[0] ?? null)} /></div>
        <div class="demo-field"><label for="demo-item">Item ID (for example, item-kind:1)</label><input id="demo-item" value={demoItem()} onInput={event => setDemoItem(event.currentTarget.value)} /></div>
      </div>
      <div class="demo-actions"><button disabled={blocked('demo:mark', loadedSpace() !== space())} aria-disabled={running('demo:mark')} data-focus="demo:mark" onClick={(event) => void markDemo(event.currentTarget)}>{demoReady() ? 'Unmark demo' : 'Mark as demo'}</button>
        <button disabled={blocked('demo:replay', loadedSpace() !== space() || !demoReady() || !cassetteFile() || !demoItem().trim())} aria-disabled={running('demo:replay')} data-focus="demo:replay" onClick={(event) => void replayCassette(event.currentTarget)}>Replay cassette</button></div>
      <Show when={claimsError()}><p role="alert">{claimsError()}</p></Show>
      <Worklist items={demoWork()} onTake={takeDemo} emptyMessage={demoHint() ? 'Enable a matching role to show this item in the worklist.' : undefined} />
      <Show when={demoWork().length === 0 && !demoHint()}><p class="empty">Enter an item ID from a listed role to see its demo work.</p></Show>
      <Show when={replayStatus()}><p role="status">{replayStatus()}</p></Show>
    </section>
    <h2 id="drafts" tabindex="-1">Pending drafts</h2><Show when={drafts.length === 0}><p class="empty">No pending drafts in this space.</p></Show><ul id="draft-list"><For each={drafts}>{(draft, index) => <li><article>
      <p class="eyebrow">Agent-assisted proposal</p><span class="kit-voice"><VoiceMark voice={draft.voice} decorative /><span><strong>{draft.author}</strong><small>{roleName(draft.voice) ? `Drafted by role ${roleName(draft.voice)}${judgeLabel(draft.voice) ? ` · judge ${judgeLabel(draft.voice)}` : ''}` : draft.voice.startsWith('agent:') ? 'Agent voice' : 'Person'}</small></span></span><h3>{labelKind(draft.kind)}</h3>
      <dl><dt>Subject</dt><dd><code><Breakable id={draft.subject} /></code></dd><dt>Basis</dt><dd>{draft.basis}</dd><dt>Source</dt><dd><Provenance capability={draft.prov.capability} source={draft.prov.source} voice={draft.voice} /></dd></dl>
      <details class="kit-provenance"><summary>Technical details</summary><p>Voice <code>{draft.voice}</code></p></details>
      <label for={`value-${draft.id}`}>Value (hex bytes)</label><textarea id={`value-${draft.id}`} rows={2} value={edits()[draft.id] ?? displayValue(draft.value)} onInput={event => { setEdits({ ...edits(), [draft.id]: event.currentTarget.value }); if (!editSources()[draft.id]) setEditSources({ ...editSources(), [draft.id]: JSON.stringify(draft) }); }} />
      <Show when={changedEdits()[draft.id]}><p role="alert">{changedEdits()[draft.id]}</p></Show>
      <div class="actions"><button disabled={blocked(`draft:${draft.id}:confirm`, loadedSpace() !== space() || !!changedEdits()[draft.id])} aria-disabled={running(`draft:${draft.id}:confirm`)} data-focus={`draft:${draft.id}:confirm`} classList={{ pri: index() === 0 }} onClick={(event) => void decide(draft.id, 'confirm', event.currentTarget)}>Confirm</button><button disabled={blocked(`draft:${draft.id}:drop`, loadedSpace() !== space())} aria-disabled={running(`draft:${draft.id}:drop`)} data-focus={`draft:${draft.id}:drop`} onClick={(event) => void decide(draft.id, 'drop', event.currentTarget)}>Drop</button></div>
    </article></li>}</For></ul>
    <section class="space-view" aria-labelledby="attitudes-title">
      <LensSwitch {...lens()} onChange={setLens} />
      <Show when={insideError()}><p role="alert" class="error">{insideError()}</p></Show>
      <InsideView nodes={graph().nodes} selected={picked()} onSelect={id => setPicked(picked() === id ? undefined : id)} flows={flows()} />
      <Show when={pickedNode()}>{node => <section class="node-detail" aria-label={`${node().label}: the attitudes behind it`}>
        <h3><Breakable id={node().label} /></h3><p class="eyebrow">Under the lens: {lensName(lens())}</p>
        <AggregateValue label={node().label} value={node().value ?? 0} />
        <Show when={(graph().behind[node().id] ?? []).length} fallback={<p class="empty">No attitudes behind this value under this lens.</p>}>
          <AttitudeTable rows={attitudeRows(graph().behind[node().id] ?? [], titles())} /></Show>
      </section>}</Show>
      <div id="attitudes-head" class="attitudes-head"><h2 id="attitudes-title" tabindex="-1">Attitudes in this space</h2>
        <Show when={targetNote()}><p id="attitude-target-note" role="status">{targetNote()}</p></Show></div>
      <button type="button" aria-pressed={sortAttitudes()} onClick={() => setSortAttitudes(value => !value)}>Sort by author{sortAttitudes() ? ' (sorted)' : ''}</button>
      <Show when={listStatus()}><p class="list-feedback" role="status">{listStatus()}</p></Show>
      <Show when={listError()}><p class="list-feedback error" role="alert">{listError()}</p></Show>
      <Show when={lensFilter(attitudes(), lens()).length} fallback={<p class="empty">{attitudes().length ? 'No stated attitudes under this lens.' : 'No stated attitudes in this space yet.'}</p>}>
        <ul class="attitude-list"><For each={sortAttitudes() ? [...lensFilter(attitudes(), lens())].sort((a, b) => a.author.localeCompare(b.author) || a.voice.localeCompare(b.voice)) : lensFilter(attitudes(), lens())}>{row => <li id={`attitude-${row.id}`} classList={{ 'linked-attitude': linkedAttitude && row.subject === linkedSubject && row.kind === linkedKind }}><article tabindex={linkedAttitude && row.subject === linkedSubject && row.kind === linkedKind ? -1 : undefined}>
          <h3>{titles()[row.subject] ?? row.subject}</h3><p class="author-line">{kindName(row.kind)} · <span class="kit-voice"><VoiceMark voice={row.voice} decorative /><span><strong>{row.author === 'self' ? row.voice === 'self' ? 'You' : 'Agent voice' : row.author}</strong><small>{row.voice === 'self' && row.prov.source.startsWith('agent-assisted:') ? `, confirmed from a draft by ${row.prov.capability}` : row.prov.capability !== 'page' ? `, stated by ${row.prov.capability}` : ' · Person'}{row.voice.startsWith('agent:') ? ` · ${row.voice}` : ''}{row.namedMod ? ` for ${row.namedMod} (named, not checked)` : ''}</small></span></span> · {row.basis} · {row.state}</p>
          <p>Subject <code><Breakable id={row.subject} /></code> · Value (bytes) <code>{row.value.join(' ')}</code></p>
          <p><Provenance capability={row.prov.capability} source={row.prov.source} voice={row.voice} /></p>
          <Show when={row.author === 'self'}><button class="danger" aria-label={`Retract ${kindName(row.kind)} for ${titles()[row.subject] ?? row.subject} (${row.subject}), ${row.voice}`} disabled={blocked(`retract:${row.id}`, loadedSpace() !== space())} aria-disabled={running(`retract:${row.id}`)} data-focus={`retract:${row.id}`} onKeyDown={guardRetractKey} onKeyUp={guardRetractKey} onClick={event => void retractAttitude(row, event.currentTarget)}>Retract</button></Show>
        </article></li>}</For></ul></Show>
    </section>
    <FontCredits />
  </main>;
}
