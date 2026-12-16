/** Shared space owner controls, owned by design/TECHNICAL.md sections 6 and 8. */
import { createEffect, createSignal, For, onMount, Show, untrack, type JSX } from 'solid-js';

type Followed = { key: string; location?: string; compromised: boolean };
type Member = { key: string; convener: boolean; 'this-home': boolean; state: 'shared' | 'silent' | 'missing' | 'excluded'; seq?: number; seen?: number; reason?: string };
type SpaceInfo = { space: string; title: string; convener: string; asker?: string; joined: boolean; members: Member[] };
type Access = { 'declared-reads': string[]; 'declared-writes': string[] };
type Result<T> = { ok: T } | { err: string };

async function call<T>(name: string, args: Record<string, unknown> = {}): Promise<T> {
  let result: Result<T>;
  try { result = await window.watane.call(name, args) as Result<T>; }
  catch (error) {
    if (error instanceof TypeError && /^(Failed to fetch|Load failed|NetworkError when attempting to fetch resource\.)$/.test(error.message)) throw new Error('Failed to fetch');
    throw error;
  }
  if ('err' in result) throw new Error(result.err);
  return result.ok;
}

const reasons: Record<string, string> = {
  form: 'The batch file is not in the expected format',
  asker_mismatch: 'The batch file is for a different asker',
  foreign_space: 'The batch file is for a different shared space',
  wrong_author: 'The batch file came from a different member than expected',
  not_member: 'The batch author is not a member of this space',
  roster_shrunk: 'The convener’s file is older or leaves out an earlier member; check the followed keys and use Fetch now.',
  excluded: 'This member is excluded from the space',
  batch_too_large: 'The batch file is too large to accept',
  refused: 'Your watane app refused to share this batch; check its permissions and try again',
  unchanged: 'This batch file was already checked; there is no new batch',
  not_followed: 'This member is no longer followed', no_location: 'This member has no web address. Ask them for a batch file and use Check file.',
  not_eligible: 'You follow this member, but not through an explicit follow of their channel; follow their channel link, or give a batch file instead',
  invalid_location: 'This member’s followed web address is not a valid HTTPS address',
  unavailable: 'Your watane app could not say whom you follow; try again.',
  not_granted: 'Fetching needs the permission “Read public files from web locations you explicitly followed”; give a batch file instead',
  not_found: 'No batch file was found', unreachable: 'This web address could not be reached. Use Fetch now to try again, or use Check file.',
  too_large: 'The batch file is too large', bad_signature: 'The file is not signed by the member it names',
  stale: 'This batch is older than the one already held', equivocation: 'Conflicting batches have the same number',
  compromised: 'This member’s key is compromised',
  space_exists: 'You already joined this space; use Fetch now on its row.',
  invite_invalid: 'This invite is invalid. Ask the convener for a new invite, then try again.',
  corrupt_store: 'This home’s shared data could not be read. Reload the page and try again.',
  not_shared: 'This space is unavailable here; check the invite and join again.',
  member_not_followed: 'This member is not followed here. Follow their channel, then try again.',
  owner_only: 'This action is available only on the owner page. Open it in your watane app and try again.',
  not_invited: 'You have not joined this shared space. Ask the convener for an invite, then join it.',
  not_convener: 'Only the convener can invite members. Ask the convener to update the shared space.',
  'Failed to fetch': 'The page could not reach your watane app. Check its connection, then reload the page and try again.',
  connection: 'The page lost its connection to your watane app. Reload the page and try again.',
  state_conflict: 'The shared space changed while you were sharing. Review it and try again.',
  state_unavailable: 'This home could not save the latest shared state. Try again.',
};
const errorCode = (error: unknown) => {
  if (error && typeof error === 'object' && 'code' in error && typeof error.code === 'string' && Object.hasOwn(reasons, error.code)) return error.code;
  return error instanceof Error ? error.message : String(error);
};
const showReason = (reason?: string, own = false) => reason === 'batch_too_large' && own ? 'The batch file is too large to share' : reason ? (reasons[reason] ?? reason.replaceAll('_', ' ')) : '';
const joinFetchCauses: Record<string, string> = {
  state_unavailable: 'this home could not save the latest shared state',
  followed_unavailable: 'your watane app could not say whom you follow',
};
/** S406: while watane refuses the fetch (`not_granted`, TECHNICAL 8.4, 8.5), every other member shows that reason; nothing is stored. */
const shown = (member: Member, refused?: string): Member => !refused || member['this-home'] || member.state === 'excluded' ? member
  : { ...member, state: member.seq ? 'silent' : 'missing', reason: refused };

export default function SharedSpaces(props: { changed?: number }) {
  const [followed, setFollowed] = createSignal<Followed[]>([]);
  const [spaces, setSpaces] = createSignal<SpaceInfo[]>([]);
  const [pending, setPending] = createSignal<Record<string, number>>({});
  const [title, setTitle] = createSignal('');
  const [invite, setInvite] = createSignal('');
  const [selected, setSelected] = createSignal<string[]>([]);
  const [file, setFile] = createSignal<File | null>(null);
  const [busy, setBusy] = createSignal(false);
  const [message, setMessage] = createSignal<string | JSX.Element>('');
  const [joinedNotice, setJoinedNotice] = createSignal<string>();
  const joinMessage = (label: string, suffix: string) => {
    setJoinedNotice(label);
    setMessage(<>Joined <bdi>{label}</bdi>{suffix}</>);
  };
  const backgroundError = (error: unknown) => {
    const reason = showReason(errorCode(error));
    const label = joinedNotice();
    setJoinedNotice(undefined);
    if (label) setMessage(<>Joined <bdi>{label}</bdi>. {reason}</>);
    else setMessage(reason);
  };
  const [refused, setRefused] = createSignal<Record<string, string>>({});
  /** Fetches a space's members; a whole-call `not_granted` from watane is kept for display (TECHNICAL 8.4). */
  const fetchMembers = async (space: string) => {
    try { const current = await call<SpaceInfo>('sharing.refresh', { space }); setRefused(({ [space]: _, ...rest }) => rest); return { current, notGranted: false as const }; }
    catch (error) {
      if (error instanceof Error && error.message === 'not_granted') setRefused(current => ({ ...current, [space]: 'not_granted' }));
      else throw error;
      return { current: undefined, notGranted: true as const };
    }
  };

  const memberCounts = new Map<string, number>();
  const reload = async () => {
    const [keys, names] = await Promise.all([call<Followed[]>('owner.followed'), call<string[]>('sharing.spaces')]);
    setFollowed(keys ?? []);
    const rows = await Promise.all((names ?? []).map(space => call<SpaceInfo>('sharing.members', { space })));
    setSpaces(rows);
    for (const row of rows) {
      const previous = memberCounts.get(row.space);
      memberCounts.set(row.space, row.members.length);
      if (previous !== undefined && row.members.length > previous) void fetchMembers(row.space).then(reload).catch(backgroundError);
    }
    const counts: Record<string, number> = {};
    for (const row of rows) {
      const access = await call<Access[]>('owner.access', { space: row.space });
      const kinds = [...new Set((access ?? []).flatMap(item => [...item['declared-reads'], ...item['declared-writes']]))];
      counts[row.space] = kinds.length ? (await call<unknown[]>('sharing.pending', { space: row.space, kinds })).length : 0;
    }
    setPending(counts);
  };
  const backgroundReload = async () => {
    const notice = untrack(joinedNotice);
    try {
      await reload();
      if (notice && joinedNotice() === notice) setJoinedNotice(undefined);
    } catch (error) { backgroundError(error); }
  };
  onMount(() => {
    void reload().then(() => Promise.all(spaces().map(row => fetchMembers(row.space)))).then(backgroundReload).catch(backgroundError);
  });
  createEffect(() => { if ((props.changed ?? 0) > 0 && untrack(() => spaces().length) > 0) void backgroundReload(); });
  const run = async (action: () => Promise<void>, own = false, joinedSpace?: () => string | undefined) => {
    setBusy(true); setMessage(''); setJoinedNotice(undefined);
    try { await action(); await reload(); } catch (error) {
      const reason = errorCode(error);
      const joined = joinedSpace?.();
      if (joined) joinMessage(joined, `. ${showReason(reason, own)}`);
      else setMessage(reason === 'no_identity'
        ? 'Sharing needs the watane app with your identity; a preview or a home without the app cannot share.' : showReason(reason, own));
    }
    finally { setBusy(false); }
  };
  const create = () => run(async () => {
    const nonce = Array.from(crypto.getRandomValues(new Uint8Array(16)), byte => byte.toString(16).padStart(2, '0')).join('');
    const space = await call<string>('owner.create-shared', { title: title().trim(), nonce, members: selected() });
    setMessage(`Made and shared ${space}. Give this invite to the people you chose.`);
    setTitle(''); setSelected([]);
  });
  const join = () => {
    let joinedLabel: string | undefined;
    return run(async () => {
      let space: string;
      try { space = await call<string>('owner.join', { invite: invite().trim() }); }
      catch (error) {
        if (errorCode(error) === 'no_location') throw new Error('The convener has no web address. Ask them to add one, then join with the invite again.');
        if (errorCode(error) === 'member_not_followed') throw new Error('The convener is not followed here. Follow their channel, then join with the invite again.');
        throw error;
      }
      joinedLabel = 'this space';
      setInvite('');
      setMessage('Joining this space. Fetching its convener’s batch.');
      // A refused fetch has no space-info. Read the joined row after the fetch so
      // the join advice can still use its title without changing the fetch order.
      const titleFor = async (current?: SpaceInfo) => {
        if (current?.title) { joinedLabel = current.title; return; }
        try { joinedLabel = (await call<SpaceInfo>('sharing.members', { space })).title || 'this space'; }
        catch { joinedLabel = 'this space'; }
      };
      try {
        const result = await fetchMembers(space);
        await titleFor(result.current);
        if (result.notGranted) {
          joinMessage(joinedLabel ?? 'this space', ', but fetching its convener’s batch needs the permission “Read public files from web locations you explicitly followed”. Grant it, or ask the convener for the batch file and use Check file.');
        } else if (result.current.members?.find(member => member.convener)?.reason === 'not_found') {
          joinMessage(joinedLabel ?? 'this space', ', but the convener’s batch file is missing. Ask the convener to write the file, or use Check file.');
        } else {
          joinMessage(joinedLabel ?? 'this space', '. Checked the convener’s batch; see its row for the result.');
        }
      }
      catch (error) {
        await titleFor();
        const reason = errorCode(error);
        joinMessage(joinedLabel ?? 'this space', ['corrupt_store', 'connection', 'Failed to fetch'].includes(reason)
          ? `. ${showReason(reason)}`
          : `, but fetching its convener’s batch failed because ${joinFetchCauses[reason] ?? 'the file could not be checked'}; use Fetch now on its row to try again.`);
      }
    }, false, () => joinedLabel);
  };
  const share = (space: string) => run(async () => { const batch = await call<{ seq: number; written: boolean }>('sharing.share', { space, changes: [] }); setMessage(`Shared batch ${batch.seq}${batch.written ? ' to the picked folder' : '; use Write file again to write the signed batch'}.`); }, true);
  const publish = (space: string) => run(async () => {
    let batch: { seq: number; written: boolean };
    try { batch = await call('owner.publish', { space }); }
    catch (error) {
      if (error instanceof Error && error.message === 'compromised') throw new Error('A member’s key is compromised. Use Share to sign a new roster before writing its file.');
      throw error;
    }
    setMessage(batch.written ? `Wrote batch ${batch.seq} to the picked folder.` : `Batch ${batch.seq} is still signed but could not be written. Try Write file again.`);
  }, true);
  const fetchSpace = (space: string) => run(async () => { await fetchMembers(space); setMessage(refused()[space] ? showReason(refused()[space]) : 'Fetched members’ newest batches.'); });
  const offer = (space: string) => run(async () => {
    const chosen = file(); if (!chosen) return;
    const bytes = Array.from(new Uint8Array(await chosen.arrayBuffer()));
    try {
      const outcome = await call<string>('owner.offer', { space, bytes });
      setMessage(outcome === 'unchanged' ? showReason(outcome) : 'Checked and accepted the batch file.');
    } finally {
      setFile(null);
      const input = document.getElementById(`batch-${space}`) as HTMLInputElement | null;
      if (input) input.value = '';
    }
  });
  const toggle = (key: string) => setSelected(selected().includes(key) ? selected().filter(item => item !== key) : [...selected(), key]);

  return <section class="shared-spaces" aria-labelledby="shared-spaces-title">
    <h2 id="shared-spaces-title">Shared spaces</h2>
    <p>A shared space is public: anyone with a member’s web address can read what they share.</p>
    <div class="shared-actions">
      <div><h3>Make a shared space</h3><label for="shared-title">Title</label><input id="shared-title" value={title()} onInput={event => setTitle(event.currentTarget.value)} />
        <fieldset><legend>Invite people you follow</legend><For each={followed().filter(key => !key.compromised)}>{person => <label><input type="checkbox" checked={selected().includes(person.key)} onChange={() => toggle(person.key)} />{person.key}</label>}</For></fieldset>
        <button disabled={busy() || !title().trim() || selected().length === 0} onClick={() => void create()}>Make and share</button></div>
      <div><h3>Join a space</h3><label for="shared-invite">Invite</label><input id="shared-invite" value={invite()} onInput={event => setInvite(event.currentTarget.value)} /><button disabled={busy() || !invite().trim()} onClick={() => void join()}>Join</button></div>
    </div>
    <Show when={message()}><p role="status">{message()}</p></Show>
    <For each={spaces()}>{entry => <article class="shared-space"><h3>{entry.title || `Shared space · ${entry.space.slice(-8)}`}</h3>
      <Show when={entry.members.some(member => member.convener && member['this-home'])}><p>Invite: <code>{entry.space}</code></p></Show>
      <ul><For each={entry.members.map(member => shown(member, refused()[entry.space]))}>{member => <li><span aria-hidden="true">● </span><code>{member.key}</code>: {member.state}{member.seq ? `, batch ${member.seq}` : ''}{member.seen ? `, received ${new Date(member.seen).toLocaleString()}` : ''}{member.reason ? `: ${showReason(member.reason)}` : ''}{member['this-home'] || member.convener ? ` (${[member['this-home'] && 'this home', member.convener && 'convener'].filter(Boolean).join(', ')})` : ''}</li>}</For></ul>
      <div class="actions"><button disabled={busy()} onClick={() => void fetchSpace(entry.space)}>Fetch now</button><button disabled={busy() || !entry.joined} onClick={() => void share(entry.space)}>Share ({pending()[entry.space] ?? 0} pending)</button><button disabled={busy() || !entry.joined} onClick={() => void publish(entry.space)}>Write file again</button></div>
      <label for={`batch-${entry.space}`}>Give a batch file</label><input id={`batch-${entry.space}`} type="file" accept=".batch,application/octet-stream" onChange={event => setFile(event.currentTarget.files?.[0] ?? null)} /><button disabled={busy() || !file()} onClick={() => void offer(entry.space)}>Check file</button>
      <p>Publish the picked Attitudes folder’s <code>attitudes/</code> next to your channel.</p>
    </article>}</For>
  </section>;
}
