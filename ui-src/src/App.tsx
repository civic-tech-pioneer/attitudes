/** Owner draft review and confirmation, the inside view and the attitude list, owned by design/TECHNICAL.md sections 6–7. */
import { createMemo, createSignal, For, onMount, Show } from 'solid-js';
import { createStore, reconcile } from 'solid-js/store';
import { parseValue } from './value';
import SharedSpaces from './SharedSpaces';
import { AggregateValue, AttitudeTable, FontCredits, InsideView, Legend, LensSwitch, Provenance, VoiceMark, Worklist, type Flow, type Lens, type WorkItem } from './kit';
import { attitudeRows, lensFilter, lensName, spaceGraph, type Attitude } from './inside';

type Access = { identity: string; "declared-reads": string[]; "declared-writes": string[]; "approved-reads": string[]; "approved-writes": string[] };
type Role = { rowKey: string; identity: string; name: string; profile: string; worklist: string; 'item-kind': string; 'output-kind': string; basis: string; mode: string; enabled: boolean };
type Claim = { item: string; worklist: string; holder: string; expires: number };
type Cassette = { identity: string; space: string; role: string; profile: string; subject: { kind: string; title: string }; answer: number[] };
type Draft = { id: string; space: string; subject: string; kind: string; value: number[]; basis: string; author: string; voice: string; prov: { capability: string; source: string } };
type DraftDate = { id: string; 'drafted-at': number | null; 'replaces-self': boolean };
type Result<T> = { ok: T } | { err: string };
type Watane = { call: (name: string, args: unknown) => Promise<Result<unknown>>; on: (handler: (event: { type: string }) => void) => void };
declare global { interface Window { watane: Watane } }

const displayValue = (value: number[]) => value.map(n => n.toString(16).padStart(2, '0')).join(' ');
const displayError = (reason: unknown) => {
  const code = reason instanceof Error ? reason.message : String(reason);
  return ({ not_granted: 'Approve the needed read and write kinds for this space.', not_demo_space: 'Mark this space as a demo before replaying.', role_disabled: 'Enable this role before replaying.', role_missing: 'That role is unavailable. Reload the space.', draft_missing: 'That draft was already handled. Reload the space.', self_statement_exists: 'You have already stated this yourself. Review the replacement before confirming.', subject_missing: 'That item was not found in this space.', value_too_large: 'The value is too large to replay.', invalid_space: 'Enter a valid space name.', not_declared: 'This capability must declare its kinds first.', owner_only: 'Only the owner page can perform this action.', corrupt_store: 'Stored attitudes could not be read.', live_attitudes_present: 'This space already has live attitudes; use a separate demo space.' } as Record<string, string>)[code] ?? code.replaceAll('_', ' ');
};
const labelKind = (kind: string) => kind.includes('#') ? kind.split('#').at(-1) ?? kind : kind;
/** A kind's short label, or the full kind when another kind shown beside it has the same short label (#88 R5.1). */
const distinctKind = (kind: string, kinds: string[]) => kinds.some(other => other !== kind && labelKind(other) === labelKind(kind)) ? kind : labelKind(kind);
/** An id with a line-break opportunity after each `:`, `/` and `#`, so it wraps between its parts (#81). */
const Breakable = (props: { id: string }) => <>{props.id.split(/(?<=[:/#])/).flatMap((part, index) => {
  const chunks = part.length > 32 ? part.match(/.{1,24}/g) ?? [part] : [part];
  return chunks.map((chunk, subIndex) => <>{index || subIndex ? <wbr /> : null}<span class="id-part">{chunk}</span></>);
})}</>;
const retractError = (reason: unknown) => reason instanceof Error && reason.message === 'attitude_missing' ? 'That attitude is no longer current: it was retracted or replaced. The list shows what is current now.' : displayError(reason);
const labelRoleKind = (kind: string, identity: string) => kind.startsWith(`${identity}#`) ? labelKind(kind) : kind;
const roleName = (voice: string) => { const parts = voice.startsWith('agent:') ? voice.slice(6).split('/') : []; return parts.length >= 4 && !parts[2].startsWith('for:') ? parts[2] : ''; };
const judgeLabel = (voice: string) => { const parts = voice.startsWith('agent:') ? voice.slice(6).split('/') : []; return parts.length === 6 && parts[4] === 'judge' ? parts[5] : ''; };
const modName = (identity: string) => (identity.split('/').at(-1) ?? identity).replace(/^./, c => c.toUpperCase());
const keyName = (identity: string) => identity.split('/')[0] ?? identity;
const shortKey = (identity: string) => { const key = keyName(identity); return key === 'local' ? 'your build' : key.length > 20 ? `${key.slice(0, 8)}…${key.slice(-8)}` : key; };
const kindLabel = (kind: string) => labelKind(kind).split('.').at(-1) ?? kind;
const displayKind = (kind: string, kinds: string[]) => { const all = [...new Set(kinds)]; return new Set(all.map(kindLabel)).size < all.length ? labelKind(kind) : kindLabel(kind); };
const unique = (values: string[]) => [...new Set(values)];
const draftDate = (time: number | null | undefined) => time == null ? 'Date not recorded: drafted before this version.' : `Drafted ${new Intl.DateTimeFormat('en-GB', { day: 'numeric', month: 'long', year: 'numeric', hour: '2-digit', minute: '2-digit' }).format(new Date(time))}.`;
const forMod = (voice: string) => voice.split('/for:')[1];



export default function App() {
  const linkParams = new URLSearchParams(window.location.search);
  const linkedSpace = linkParams.get('space')?.trim();
  const linkedSubject = linkParams.get('subject');
  const linkedKind = linkParams.get('kind');
  const linkedMod = linkParams.get('mod');
  const linkedAttitude = linkedSubject !== null && linkedKind !== null;
  const linkIncomplete = (linkedSubject !== null) !== (linkedKind !== null);
  const invalidLinkedSpace = !!linkedSpace && /[\p{Cc}\p{Cf}]/u.test(linkedSpace);
  let linkedLoadPending = !!linkedSpace && !invalidLinkedSpace;
  let fallbackScrollPending = invalidLinkedSpace;
  let foregroundRefresh: Promise<void> | null = null;
  let backgroundWaiting = false;
  let backgroundRefresh: Promise<void> | null = null;
  let linkedModPending = !!linkedMod;
  let listSpace: string | null = null;
  const [space, setSpace] = createSignal(linkedSpace && !invalidLinkedSpace ? linkedSpace : 'default');
  const [linkNote, setLinkNote] = createSignal(invalidLinkedSpace ? 'Linked space could not be opened. Showing default instead.' : '');
  const [loadedSpace, setLoadedSpace] = createSignal<string | null>(null);
  const [drafts, setDrafts] = createStore<Draft[]>([]);
  const [draftReviews, setDraftReviews] = createSignal<Record<string, { date: number | null; replaces: boolean }>>({});
  const [draftTitles, setDraftTitles] = createSignal<Record<string, string>>({});
  let titleSpace: string | null = null;
  const titleAttempts = new Set<string>();
  const [access, setAccess] = createStore<Access[]>([]);
  const [selfStateAccess, setSelfStateAccess] = createSignal<string[]>([]);
  const [selfIdentity, setSelfIdentity] = createSignal('');
  const newReads = (row: Access) => row['declared-reads'].filter(kind => !row['approved-reads'].includes(kind));
  const newWrites = (row: Access) => row['declared-writes'].filter(kind => !row['approved-writes'].includes(kind));
  const awaiting = (row: Access) => newReads(row).length > 0 || newWrites(row).length > 0;
  const consentNeeded = (row: Access) => row['approved-writes'].length > 0 && !selfStateAccess().includes(row.identity);
  const [accessOrder, setAccessOrder] = createSignal<string[]>([]);
  const [requestChanged, setRequestChanged] = createSignal<Record<string, boolean>>({});
  const [reviewFailed, setReviewFailed] = createSignal(false);
  const orderedAccess = createMemo(() => accessOrder().map(identity => access.find(row => row.identity === identity)).filter((row): row is Access => !!row));
  const primaryMod = createMemo(() => linkedMod && access.some(row => row.identity === linkedMod && (consentNeeded(row) || awaiting(row))) ? linkedMod : orderedAccess().find(row => consentNeeded(row) || awaiting(row))?.identity);
  const sameNamed = (identity: string) => access.some(row => row.identity !== identity && modName(row.identity) === modName(identity));
  const modInfo = (identity: string, exactCollision = false) => {
    const parts = identity.split('/');
    const valid = parts.length === 2 && parts.every(part => /^[A-Za-z0-9._-]+$/.test(part));
    const name = valid ? modName(identity) : identity;
    const relation = keyName(identity) === 'local' ? 'A build of your own' : selfIdentity() && keyName(selfIdentity()) === keyName(identity) ? 'Same publisher as Attitudes' : selfIdentity() ? 'Another publisher' : 'Publisher key';
    const key = exactCollision && sameNamed(identity) ? identity : shortKey(identity);
    return { valid, name, relation, key, text: valid ? `“${name}” (${relation} · ${key})` : `an owner named “${identity}” by this mod, not a mod installed here` };
  };
  const ModLabel = (props: { identity: string; exactCollision?: boolean }) => <span class="mod-label"><Show when={modInfo(props.identity).valid} fallback={<>an owner named <code>{props.identity}</code> by this mod, not a mod installed here</>}><q class="mod-name">{modInfo(props.identity).name}</q> <span class="mod-relation">({modInfo(props.identity).relation} · <code>{modInfo(props.identity, props.exactCollision).key}</code>)</span></Show></span>;
  const voiceSummary = (voice: string, namedMod?: string | null) => {
    if (!voice.startsWith('agent:')) return '';
    const parts = voice.slice(6).split('/');
    return `agent${roleName(voice) ? ` · ${roleName(voice)} / ${parts[3]}` : ''}${judgeLabel(voice) ? ` · judge ${judgeLabel(voice)}` : ''}${forMod(voice) && !namedMod ? ` for ${modInfo(forMod(voice)).text}` : ''}`;
  };
  const ownKindsFrom = (row: Access, kinds: string[]) => kinds.filter(kind => kind.startsWith(`${row.identity}#`) || !kind.includes('#'));
  const foreignGroupsFrom = (row: Access, kinds: string[]) => unique(kinds.filter(kind => kind.includes('#') && !kind.startsWith(`${row.identity}#`)).map(kind => kind.split('#')[0])).map(identity => ({ identity, kinds: kinds.filter(kind => kind.startsWith(`${identity}#`)) }));
  const accessState = (row: Access) => consentNeeded(row) ? 'Needs your consent' : awaiting(row) ? 'Asks for access' : selfStateAccess().includes(row.identity) ? 'Approved, also to state as you' : 'Approved';
  const accessKinds = (row: Access) => unique([...row['declared-reads'], ...row['declared-writes']]);
  const KindLabels = (props: { kinds: string[]; all: string[] }) => <>{props.kinds.map((kind, index) => <>{index ? ', ' : ''}<code>{displayKind(kind, props.all)}</code></>)}</>;
  const requestSignature = (row: Access) => JSON.stringify([row['declared-reads'], row['declared-writes']]);
  const countText = (count: number, singular: string, plural: string) => count ? `${count} ${count === 1 ? singular : plural}` : '';
  const [roles, setRoles] = createStore<Role[]>([]);
  const [rolesError, setRolesError] = createSignal('');
  const [claims, setClaims] = createSignal<Claim[]>([]);
  const [claimsError, setClaimsError] = createSignal('');
  const restoreFocus = (button: HTMLButtonElement, identity?: string) => queueMicrotask(() => {
    const key = button.dataset.focus;
    const current = key ? Array.from(document.querySelectorAll<HTMLButtonElement>('button[data-focus]')).find(row => row.dataset.focus === key) : null;
    const card = key?.endsWith(':allow-self') ? Array.from(document.querySelectorAll<HTMLButtonElement>('button[data-focus]')).find(row => row.dataset.focus === key.replace(/:allow-self$/, ':withdraw')) : null;
    const sameCard = identity ? Array.from(document.querySelectorAll<HTMLElement>('section[aria-labelledby="access-title"] article')).find(row => row.dataset.identity === identity) : null;
    const nextCard = document.querySelector<HTMLElement>('section[aria-labelledby="access-title"] button.pri');
    (current ?? card ?? sameCard ?? nextCard ?? (button.isConnected ? button : document.querySelector<HTMLInputElement>('#space')))?.focus();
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
  let ackFocusMovedAt = -Infinity;
  const suppressedAckKeys = new Set<string>();
  const guardAckKey = (event: KeyboardEvent) => {
    if (event.key !== 'Enter' && event.key !== ' ') return;
    if (event.type === 'keyup') {
      if (suppressedAckKeys.delete(event.key) || performance.now() - ackFocusMovedAt < KEY_GUARD_MS) event.preventDefault();
    } else if (event.repeat || performance.now() - ackFocusMovedAt < KEY_GUARD_MS) {
      suppressedAckKeys.add(event.key);
      event.preventDefault();
    }
  };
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
    if (background && (foregroundRefresh || backgroundRefresh)) {
      backgroundWaiting = true;
      return foregroundRefresh ?? backgroundRefresh!;
    }
    const run = async () => {
    const target = (background ? loadedSpace() ?? space() : space()).trim();
    const previousLoadedSpace = loadedSpace();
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
      if (!background) setSpace(target);
      if (!background && target !== loadedSpace()) setLoadedSpace(null);
      if (!background) setDraftReviews({});
      setReviewFailed(false);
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
      try {
        const own = await window.watane.call('owner.self-identity', null);
        if ('ok' in own && typeof own.ok === 'string') setSelfIdentity(own.ok);
      } catch { /* The full identity on each card still distinguishes publishers. */ }
      const selfState = await window.watane.call('owner.self-state-access', { space: target });
      if ('err' in selfState) throw new Error(selfState.err);
      const ownConsent = Array.isArray(selfState.ok) ? selfState.ok as string[] : [];
      const previousRequests = new Map(access.map(row => [row.identity, requestSignature(row)]));
      setSelfStateAccess(ownConsent);
      const focusedApproval = document.activeElement instanceof HTMLButtonElement && /:approve(?:-all)?$|:allow-self$/.test(document.activeElement.dataset.focus ?? '')
        ? document.activeElement.closest<HTMLElement>('article[data-identity]')?.dataset.identity : undefined;
      const newlyChanged = rows.filter(row => previousRequests.has(row.identity) && previousRequests.get(row.identity) !== requestSignature(row)).map(row => row.identity);
      setRequestChanged(current => previousLoadedSpace === target ? Object.fromEntries(rows.map(row => [row.identity, !!current[row.identity] || newlyChanged.includes(row.identity)])) : {});
      if (newlyChanged.length && actionStatus().startsWith('You have read the new request from ')) setActionStatus('');
      setAccess(reconcile(rows, { key: 'identity' }));
      if (focusedApproval && newlyChanged.includes(focusedApproval)) queueMicrotask(() => {
        const note = Array.from(document.querySelectorAll<HTMLButtonElement>('button[data-focus]')).find(button => button.dataset.focus === `access:${focusedApproval}:acknowledge`);
        if (note) { note.focus({ preventScroll: true }); ackFocusMovedAt = performance.now(); }
      });
      if (background && previousLoadedSpace === target && accessOrder().length) {
        setAccessOrder(current => [...current.filter(identity => rows.some(row => row.identity === identity)), ...rows.map(row => row.identity).filter(identity => !current.includes(identity))]);
      } else {
        setAccessOrder([...rows].sort((a, b) => Number(b['approved-writes'].length > 0 && !ownConsent.includes(b.identity)) - Number(a['approved-writes'].length > 0 && !ownConsent.includes(a.identity)) || Number(awaiting(b)) - Number(awaiting(a)) || a.identity.localeCompare(b.identity)).map(row => row.identity));
      }
      try {
        const dates = await window.watane.call('owner.draft-dates', { space: target });
        if ('ok' in dates && Array.isArray(dates.ok)) setDraftReviews(Object.fromEntries((dates.ok as DraftDate[]).map(row => [row.id, { date: row['drafted-at'], replaces: row['replaces-self'] }])));
        else { setDraftReviews({}); setReviewFailed(true); }
      } catch { setDraftReviews({}); setReviewFailed(true); }
      if (titleSpace !== target) { titleSpace = target; titleAttempts.clear(); setDraftTitles({}); }
      const names: Record<string, string> = { ...draftTitles() };
      for (const draft of incoming) {
        if (titleAttempts.has(draft.subject)) continue;
        titleAttempts.add(draft.subject);
        try {
          const found = await window.watane.call('api.get', { id: draft.subject });
          if ('ok' in found && found.ok && typeof (found.ok as { title?: unknown }).title === 'string') names[draft.subject] = (found.ok as { title: string }).title;
        } catch { /* The subject id remains available if its title cannot be read. */ }
      }
      setDraftTitles(names);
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
      if (!background) setSelected(Object.fromEntries(rows.map(row => [row.identity, { reads: row['approved-reads'], writes: row['approved-writes'] }])));
      setLoadedSpace(target);
      if (linkedModPending && rows.some(row => row.identity === linkedMod)) {
        linkedModPending = false;
        queueMicrotask(() => {
          const action = rows.find(item => item.identity === linkedMod)?.['approved-writes'].length && !selfStateAccess().includes(linkedMod!) ? 'allow-self' : 'approve-all';
          const card = Array.from(document.querySelectorAll<HTMLElement>('section[aria-labelledby="access-title"] article')).find(row => row.dataset.identity === linkedMod);
          const button = Array.from(document.querySelectorAll<HTMLButtonElement>('button[data-focus]')).find(row => row.dataset.focus === `access:${linkedMod}:${action}`);
          card?.scrollIntoView?.();
          (button ?? card)?.focus({ preventScroll: true });
        });
      }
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
    if (background) {
      const pending = run();
      backgroundRefresh = pending;
      void pending.finally(() => {
        if (backgroundRefresh !== pending) return;
        backgroundRefresh = null;
        if (backgroundWaiting && !foregroundRefresh) { backgroundWaiting = false; void refresh(true); }
      });
      return pending;
    }
    const pending = Promise.resolve().then(async () => { if (backgroundRefresh) await backgroundRefresh; await run(); });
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
    if (action === 'confirm' && !draftReviews()[id]) { reportError('Could not check whether you already stated this. Load the space and try again.'); return; }
    if (action === 'confirm' && changedEdits()[id]) { reportError('This draft changed elsewhere. Load the space before confirming.'); return; }
    const edit = edits()[id];
    const value = edit === undefined ? null : parseValue(edit);
    if (action === 'confirm' && edit !== undefined && (value === null || value.length === 0)) { reportError('Enter bytes as two hex digits separated by spaces.'); return; }
    start(button);
    try {
      const decision = action === 'confirm' && draftReviews()[id].replaces ? 'replace' : action;
      const result = await window.watane.call('owner.confirm', { space: target, decisions: [{ id, action: decision, value: action === 'confirm' ? value : null }] });
      const gone = action === 'drop' && 'err' in result && result.err === 'draft_missing';
      if ('err' in result && !gone) throw new Error(result.err);
      setEdits(current => { const next = { ...current }; delete next[id]; return next; });
      setEditSources(current => { const next = { ...current }; delete next[id]; return next; });
      setChangedEdits(current => { const next = { ...current }; delete next[id]; return next; });
      await refresh();
      setActionStatus(gone ? 'That draft was already handled elsewhere; it is no longer listed.' : action === 'confirm' ? decision === 'replace' ? 'Draft confirmed. If your statement was still current, this draft replaced it.' : 'Draft confirmed.' : 'Draft dropped.');
    } catch (reason) {
      if (reason instanceof Error && reason.message === 'self_statement_exists') setDraftReviews(current => ({ ...current, [id]: { date: current[id]?.date ?? null, replaces: true } }));
      reportError(reason);
    }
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
  const acknowledgeRequest = (identity: string, button: HTMLButtonElement) => {
    if (!requestChanged()[identity] || loadedSpace() !== space()) return;
    const card = button.closest('article');
    setRequestChanged(current => ({ ...current, [identity]: false }));
    setActionStatus(`You have read the new request from ${modInfo(identity).text}. Nothing was approved yet.`);
    queueMicrotask(() => card?.focus());
  };
  const changeAccess = async (identity: string, action: 'approve' | 'approve-all' | 'allow-self' | 'withdraw' | 'remove', button: HTMLButtonElement) => {
    if (busy()) return;
    const target = loadedSpace();
    if (!target || target !== space()) return;
    if (requestChanged()[identity] && (action === 'approve' || action === 'approve-all' || action === 'allow-self')) return;
    if (action === 'remove' && !window.confirm(`Remove ${modInfo(identity).text}'s declaration and approvals in every space?`)) return;
    const shown = access.find(row => row.identity === identity);
    if (!shown) return;
    const reads = [...shown['declared-reads']];
    const writes = [...shown['declared-writes']];
    const chosen = selected()[identity] ?? { reads: [], writes: [] };
    const choices = action === 'approve-all' ? { reads, writes } : { reads: chosen.reads.filter(kind => reads.includes(kind)), writes: chosen.writes.filter(kind => writes.includes(kind)) };
    const label = modInfo(identity).text;
    start(button);
    try {
      // Approval uses the displayed snapshot; the host checks it against its current declaration.
      const result = action === 'remove'
        ? await window.watane.call('owner.remove', { identity })
        : action === 'withdraw'
          ? await window.watane.call('owner.withdraw', { space: target, identity })
          : action === 'allow-self'
            ? await window.watane.call('owner.allow-self-state', { space: target, identity })
          : await window.watane.call('owner.approve', { space: target, identity, reads: choices.reads, writes: choices.writes });
      if ('err' in result) throw new Error(result.err);
      await refresh();
      setActionStatus(action === 'approve-all' ? `Approved all requested access for ${label} in ${target}.` : action === 'approve' ? `Approved access for ${label} in ${target}.` : action === 'allow-self' ? `Allowed ${label} to state as you in ${target}.` : action === 'withdraw' ? `Withdrew access for ${label} in ${target}.` : `Removed ${label}.`);
    } catch (reason) { reportError(action === 'withdraw' && reason instanceof Error && reason.message === 'not_granted' ? 'Withdrawal was refused. Reload the space and try again.' : reason); }
    finally { setBusy(false); restoreFocus(button, identity); }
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
    <header><p class="eyebrow">Attitudes / owner review</p><h1>Attitudes</h1><p>Space: <b>{loadedSpace() ?? space()}</b></p><p>Draft proposals count as yours only after you confirm them. A new write approval can let a mod state as you at once; an older approval may still need your consent.</p><Legend /></header>
    <section class="controls"><label for="space">Space</label><input id="space" value={space()} onInput={event => { setSpace(event.currentTarget.value); setDemoReady(false); setReplayStatus(''); setActionStatus(''); }} onKeyDown={event => { if (event.key === 'Enter') void refresh(); }} /><button classList={{ pri: !primaryMod() && drafts.length === 0 }} onClick={() => void refresh()}>Load space</button></section>
    <SharedSpaces changed={sharedChange()} />
    <Show when={linkNote()}><p role="status">{linkNote()}</p></Show>
    <Show when={loadedSpace() !== space()}><p role="status">Load space before taking action.</p></Show>
    <Show when={error()}><p role="alert" class="error">{error()}</p></Show>
    <Show when={actionStatus()}><p role="status">{actionStatus()}</p></Show>
    <section aria-labelledby="access-title"><h2 id="access-title">What mods may do here</h2><p>This holds for the space “{loadedSpace() ?? space()}” only. {[
      countText(access.filter(row => awaiting(row)).length, 'mod asks for access', 'mods ask for access'),
      countText(access.filter(row => consentNeeded(row)).length, 'mod needs your consent', 'mods need your consent'),
      countText(access.filter(row => !awaiting(row) && !consentNeeded(row)).length, 'mod is approved', 'mods are approved'),
    ].filter(Boolean).join(', ') || 'No mods have requested access'}.</p>
      <For each={orderedAccess()}>{row => <article tabindex="-1" data-identity={row.identity} classList={{ came: linkedMod === row.identity }}><div class="mod-head"><h3><ModLabel identity={row.identity} exactCollision /></h3><span classList={{ state: true, ask: awaiting(row) || consentNeeded(row) }}>{accessState(row)}</span></div><Show when={sameNamed(row.identity)}><p class="by">This is not the other mod with the same name.</p></Show>
        <Show when={requestChanged()[row.identity]}><div class="note" role="status"><p>This request changed. Review the new request before approving.</p><button data-focus={`access:${row.identity}:acknowledge`} onKeyDown={guardAckKey} onKeyUp={guardAckKey} onClick={event => acknowledgeRequest(row.identity, event.currentTarget)}>I have read the new request</button></div></Show>
        <Show when={awaiting(row)}><ul class="asks"><Show when={ownKindsFrom(row, newWrites(row)).length}><li classList={{ 'access-warning': row['approved-writes'].length === 0 }}><b>State its own {ownKindsFrom(row, newWrites(row)).length} {ownKindsFrom(row, newWrites(row)).length === 1 ? 'kind' : 'kinds'}, as you and as its agent.</b> They count at once; Attitudes does not check that it was you.<br/><span class="kinds"><KindLabels kinds={ownKindsFrom(row, newWrites(row))} all={accessKinds(row)} /></span></li></Show><Show when={ownKindsFrom(row, newReads(row)).length}><li><b>Read its own {ownKindsFrom(row, newReads(row)).length} {ownKindsFrom(row, newReads(row)).length === 1 ? 'kind' : 'kinds'}.</b><br/><span class="kinds"><KindLabels kinds={ownKindsFrom(row, newReads(row))} all={accessKinds(row)} /></span></li></Show><For each={foreignGroupsFrom(row, newReads(row))}>{group => <li><b>Read {group.kinds.length} {group.kinds.length === 1 ? 'kind' : 'kinds'} of another mod.</b> <span class="foreign"><ModLabel identity={group.identity} /></span> <span class="kinds"><KindLabels kinds={group.kinds} all={accessKinds(row)} /></span></li>}</For><For each={foreignGroupsFrom(row, newWrites(row))}>{group => <li><b>State {group.kinds.length} {group.kinds.length === 1 ? 'kind' : 'kinds'} of another mod.</b> <span class="foreign"><ModLabel identity={group.identity} /></span> <span class="kinds"><KindLabels kinds={group.kinds} all={accessKinds(row)} /></span></li>}</For></ul></Show>
        <Show when={row['approved-reads'].length || row['approved-writes'].length}><div class="approved"><p class="eyebrow">Already approved</p><Show when={row['approved-reads'].length}><p>Read: <span class="kinds"><KindLabels kinds={row['approved-reads']} all={accessKinds(row)} /></span></p></Show><Show when={row['approved-writes'].length}><p>State: <span class="kinds"><KindLabels kinds={row['approved-writes']} all={accessKinds(row)} /></span></p></Show></div></Show>
        <Show when={consentNeeded(row)}><p class="note">This mod may draft for you, but not state as you.</p><p>If you allow it, what you do on this mod's page counts at once. Attitudes does not check that it was you.</p></Show>
        <div class="actions"><Show when={consentNeeded(row)}><button classList={{ pri: primaryMod() === row.identity }} disabled={blocked(`access:${row.identity}:allow-self`, loadedSpace() !== space() || !!requestChanged()[row.identity])} aria-disabled={running(`access:${row.identity}:allow-self`)} data-focus={`access:${row.identity}:allow-self`} onClick={event => void changeAccess(row.identity, 'allow-self', event.currentTarget)}>Let this mod state as you</button><span class="kinds">For approved write kinds: <KindLabels kinds={row['approved-writes']} all={accessKinds(row)} /></span></Show><Show when={awaiting(row)}><button classList={{ pri: primaryMod() === row.identity && !consentNeeded(row) }} disabled={blocked(`access:${row.identity}:approve-all`, loadedSpace() !== space() || !!requestChanged()[row.identity])} aria-disabled={running(`access:${row.identity}:approve-all`)} data-focus={`access:${row.identity}:approve-all`} onClick={(event) => void changeAccess(row.identity, 'approve-all', event.currentTarget)}>Approve all of this</button></Show><Show when={row['approved-reads'].length || row['approved-writes'].length}><button disabled={blocked(`access:${row.identity}:withdraw`, loadedSpace() !== space())} aria-disabled={running(`access:${row.identity}:withdraw`)} data-focus={`access:${row.identity}:withdraw`} onClick={(event) => void changeAccess(row.identity, 'withdraw', event.currentTarget)}>Withdraw access</button></Show></div>
        <details class="choose"><summary>{awaiting(row) ? 'Choose…' : 'Change…'}</summary><p class="eyebrow">Read kinds</p><For each={row['declared-reads']}>{kind => <label class="choice"><input type="checkbox" checked={(selected()[row.identity]?.reads ?? []).includes(kind)} onChange={() => toggle(row.identity, 'reads', kind)} />{kind}</label>}</For>
        <p class="eyebrow">Write kinds</p><For each={row['declared-writes']}>{kind => <label class="choice"><input type="checkbox" checked={(selected()[row.identity]?.writes ?? []).includes(kind)} onChange={() => toggle(row.identity, 'writes', kind)} />{kind}</label>}</For>
        <button disabled={blocked(`access:${row.identity}:approve`, loadedSpace() !== space() || !!requestChanged()[row.identity] || ((selected()[row.identity]?.reads.length ?? 0) + (selected()[row.identity]?.writes.length ?? 0) === 0))} data-focus={`access:${row.identity}:approve`} onClick={event => void changeAccess(row.identity, 'approve', event.currentTarget)}>Approve selected</button> <button class="danger" disabled={blocked(`access:${row.identity}:remove`, loadedSpace() !== space())} data-focus={`access:${row.identity}:remove`} onClick={event => void changeAccess(row.identity, 'remove', event.currentTarget)}>Remove declaration</button></details>
        <details class="full-names"><summary>{awaiting(row) ? 'Full names' : 'Everything this mod may do here'}</summary><p class="full"><code>{row.identity}</code></p><For each={accessKinds(row)}>{kind => <p class="full"><code>{kind}</code></p>}</For></details>
      </article>}</For>
    </section>
    <section aria-labelledby="roles-title"><h2 id="roles-title">Agent roles</h2><Show when={rolesError()}><p role="alert" class="error">{rolesError()}</p></Show><p>Enable a role for this space to allow it to take work and produce its stated or draft output.</p>
      <For each={roles}>{role => <article><h3><VoiceMark voice={`agent:${role.identity}/${role.name}/${role.profile}`} /> {role.name}</h3><p>By <ModLabel identity={role.identity} /> · profile <code>{role.profile}</code></p><details class="full-names"><summary>Full voice</summary><code>{`agent:${role.identity}/${role.name}/${role.profile}`}</code></details><p>Worklist: {labelRoleKind(role.worklist, role.identity)} · {labelRoleKind(role['item-kind'], role.identity)} → {labelRoleKind(role['output-kind'], role.identity)} · {role.basis} · {role.mode}</p><button disabled={blocked(`role:${role.identity}:${role.name}:${role.profile}`, loadedSpace() !== space())} aria-disabled={running(`role:${role.identity}:${role.name}:${role.profile}`)} data-focus={`role:${role.identity}:${role.name}:${role.profile}`} onClick={(event) => void changeRole(role, event.currentTarget)}>{role.enabled ? 'Disable role' : 'Enable role'}</button></article>}</For>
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
    <h2 id="drafts" tabindex="-1">Waiting for your yes ({drafts.length})</h2><p>A draft changes nothing until you confirm it.</p><Show when={drafts.length === 0}><p class="empty">No pending drafts in this space.</p></Show><ul id="draft-list"><For each={drafts}>{(draft, index) => <li><article>
      <p class="eyebrow">Draft · <code>{displayKind(draft.kind, drafts.map(row => row.kind))}</code><Show when={draft.kind.includes('#') && distinctKind(draft.kind, drafts.map(row => row.kind)) === draft.kind}> of <ModLabel identity={draft.kind.split('#')[0]} /></Show></p><h3>{draftTitles()[draft.subject] ?? <Breakable id={draft.subject} />}</h3><p>Proposed by <ModLabel identity={draft.prov.capability} />'s agent<Show when={roleName(draft.voice)}> (role <code>{roleName(draft.voice)}</code><Show when={judgeLabel(draft.voice)}> · judge <code>{judgeLabel(draft.voice)}</code></Show>)</Show><Show when={forMod(draft.voice)}>, for <ModLabel identity={forMod(draft.voice)} /> (named by the proposer, not checked)</Show>. {draftReviews()[draft.id] ? draftDate(draftReviews()[draft.id].date) : reviewFailed() ? 'Draft date could not be read.' : 'Checking draft date…'}</p>
      <Show when={draftReviews()[draft.id]?.replaces}><p class="note">You have already stated this yourself. If you confirm, this draft replaces what you said.</p></Show>
      <Show when={!draftReviews()[draft.id]}><p class="note">{reviewFailed() ? 'Could not check whether you already stated this. Load the space and try again.' : 'Checking whether you already stated this…'}</p></Show>
      <details class="draft-value"><summary>Value and source</summary><dl><Show when={draftTitles()[draft.subject]}><dt>Subject</dt><dd><code><Breakable id={draft.subject} /></code></dd></Show><dt>Basis</dt><dd>{draft.basis}</dd><dt>Source</dt><dd><Provenance capability={draft.prov.capability} source={draft.prov.source} voice={draft.voice} /></dd></dl>
      <details class="full-names"><summary>Full names</summary><code><Breakable id={draft.kind} /></code></details>
      <details class="kit-provenance"><summary>Technical details</summary><p>Voice <code>{draft.voice}</code></p></details>
      <label for={`value-${draft.id}`}>Value (hex bytes)</label><textarea id={`value-${draft.id}`} rows={2} value={edits()[draft.id] ?? displayValue(draft.value)} onInput={event => { setEdits({ ...edits(), [draft.id]: event.currentTarget.value }); if (!editSources()[draft.id]) setEditSources({ ...editSources(), [draft.id]: JSON.stringify(draft) }); }} /></details>
      <Show when={changedEdits()[draft.id]}><p role="alert">{changedEdits()[draft.id]}</p></Show>
      <div class="actions"><button disabled={blocked(`draft:${draft.id}:confirm`, loadedSpace() !== space() || !!changedEdits()[draft.id] || !draftReviews()[draft.id])} aria-disabled={running(`draft:${draft.id}:confirm`)} data-focus={`draft:${draft.id}:confirm`} classList={{ pri: index() === 0 && !primaryMod() }} onClick={(event) => void decide(draft.id, 'confirm', event.currentTarget)}>{draftReviews()[draft.id]?.replaces ? 'Replace mine with this' : 'Confirm'}</button><button disabled={blocked(`draft:${draft.id}:drop`, loadedSpace() !== space())} aria-disabled={running(`draft:${draft.id}:drop`)} data-focus={`draft:${draft.id}:drop`} onClick={(event) => void decide(draft.id, 'drop', event.currentTarget)}>Drop</button></div>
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
          <h3>{titles()[row.subject] ?? <Breakable id={row.subject} />}</h3><p class="author-line"><code>{labelKind(row.kind)}</code><Show when={row.kind.includes('#') && kindName(row.kind) === row.kind}> of <ModLabel identity={row.kind.split('#')[0]} /></Show> · <span class="kit-voice"><VoiceMark voice={row.voice} decorative /><span><strong>{row.author === 'self' ? row.voice === 'self' ? 'You' : 'Agent voice' : row.author}</strong><small>{row.voice === 'self' && row.prov.source.startsWith('agent-assisted:') ? `, confirmed from a draft by ${modInfo(row.prov.capability).text}` : row.prov.capability !== 'page' ? `, stated by ${modInfo(row.prov.capability).text}` : ' · Person'}{row.voice.startsWith('agent:') ? ` · ${voiceSummary(row.voice, row.namedMod)}` : ''}{row.namedMod ? ` for ${modInfo(row.namedMod).text} (named, not checked)` : ''}</small></span></span> · {row.basis} · {row.state}</p>
          <Show when={row.voice.startsWith('agent:')}><details class="full-names"><summary>Full voice</summary><code>{row.voice}</code></details></Show>
          <Show when={row.prov.capability !== 'page' || row.namedMod || row.kind.includes('#') && kindName(row.kind) === row.kind}><details class="full-names"><summary>Full names</summary><p class="full"><code>{row.prov.capability}</code></p><Show when={row.namedMod}><p class="full"><code>{row.namedMod}</code> (named, not checked)</p></Show><p class="full"><code><Breakable id={row.kind} /></code></p></details></Show>
          <p>Subject <code><Breakable id={row.subject} /></code> · Value (bytes) <code>{row.value.join(' ')}</code></p>
          <p><Provenance capability={row.prov.capability} source={row.prov.source} voice={row.voice} /></p>
          <Show when={row.author === 'self'}><button class="danger" aria-label={`Retract ${kindName(row.kind)} for ${titles()[row.subject] ?? row.subject} (${row.subject}), ${row.voice}`} disabled={blocked(`retract:${row.id}`, loadedSpace() !== space())} aria-disabled={running(`retract:${row.id}`)} data-focus={`retract:${row.id}`} onKeyDown={guardRetractKey} onKeyUp={guardRetractKey} onClick={event => void retractAttitude(row, event.currentTarget)}>Retract</button></Show>
        </article></li>}</For></ul></Show>
    </section>
    <FontCredits />
  </main>;
}
