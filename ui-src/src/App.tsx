/** Owner draft review and confirmation, owned by design/TECHNICAL.md sections 6–7. */
import { createSignal, For, onMount, Show } from 'solid-js';
import { parseValue } from './value';
import { AttitudeTable, AuthorVoice, Provenance, Subject } from './kit';

type Access = { identity: string; "declared-reads": string[]; "declared-writes": string[]; "approved-reads": string[]; "approved-writes": string[] };
type Role = { identity: string; name: string; profile: string; worklist: string; 'item-kind': string; 'output-kind': string; basis: string; mode: string; enabled: boolean };
type Draft = { id: string; space: string; subject: string; kind: string; value: number[]; basis: string; author: string; voice: string; prov: { capability: string; source: string } };
type Result<T> = { ok: T } | { err: string };
type Watane = { call: (name: string, args: unknown) => Promise<Result<unknown>>; on: (handler: (event: { type: string }) => void) => void };
declare global { interface Window { watane: Watane } }

const displayValue = (value: number[]) => value.map(n => n.toString(16).padStart(2, '0')).join(' ');


export default function App() {
  const [space, setSpace] = createSignal('default');
  const [loadedSpace, setLoadedSpace] = createSignal<string | null>(null);
  const [drafts, setDrafts] = createSignal<Draft[]>([]);
  const [access, setAccess] = createSignal<Access[]>([]);
  const [roles, setRoles] = createSignal<Role[]>([]);
  const [selected, setSelected] = createSignal<Record<string, { reads: string[]; writes: string[] }>>({});
  const [edits, setEdits] = createSignal<Record<string, string>>({});
  const [error, setError] = createSignal('');
  const [busy, setBusy] = createSignal(false);

  const refresh = async () => {
    try {
      const target = space();
      setLoadedSpace(null);
      const result = await window.watane.call('api.drafts', { space: target });
      if ('err' in result) throw new Error(result.err);
      setDrafts(result.ok as Draft[]);
      const permissions = await window.watane.call('owner.access', { space: target });
      if ('err' in permissions) throw new Error(permissions.err);
      const rows = permissions.ok as Access[];
      setAccess(rows);
      const availableRoles = await window.watane.call('api.roles', { space: target });
      if ('err' in availableRoles) throw new Error(availableRoles.err);
      setRoles(Array.isArray(availableRoles.ok) ? availableRoles.ok as Role[] : []);
      setSelected(Object.fromEntries(rows.map(row => [row.identity, { reads: row['approved-reads'], writes: row['approved-writes'] }])));
      setLoadedSpace(target);
      setError('');
    } catch (reason) { setError(String(reason)); }
  };
  const decide = async (id: string, action: 'confirm' | 'drop') => {
    const target = loadedSpace();
    if (!target || target !== space()) return;
    const edit = edits()[id];
    const value = edit === undefined ? null : parseValue(edit);
    if (action === 'confirm' && edit !== undefined && value === null) { setError('Enter bytes as two hex digits separated by spaces.'); return; }
    setBusy(true);
    try {
      const result = await window.watane.call('owner.confirm', { space: target, decisions: [{ id, action, value: action === 'confirm' ? value : null }] });
      if ('err' in result) throw new Error(result.err);
      await refresh();
    } catch (reason) { setError(String(reason)); }
    finally { setBusy(false); }
  };
  const toggle = (identity: string, operation: 'reads' | 'writes', kind: string) => {
    const current = selected()[identity] ?? { reads: [], writes: [] };
    const values = current[operation].includes(kind) ? current[operation].filter(value => value !== kind) : [...current[operation], kind];
    setSelected({ ...selected(), [identity]: { ...current, [operation]: values } });
  };
  const changeAccess = async (identity: string, action: 'approve' | 'withdraw' | 'remove') => {
    const target = loadedSpace();
    if (!target || target !== space()) return;
    if (action === 'remove' && !window.confirm(`Remove ${identity}'s declaration and approvals in every space?`)) return;
    setBusy(true);
    try {
      const choices = selected()[identity] ?? { reads: [], writes: [] };
      const result = action === 'remove'
        ? await window.watane.call('owner.remove', { identity })
        : action === 'withdraw'
          ? await window.watane.call('owner.withdraw', { space: target, identity })
          : await window.watane.call('owner.approve', { space: target, identity, reads: choices.reads, writes: choices.writes });
      if ('err' in result) throw new Error(result.err);
      await refresh();
    } catch (reason) { setError(String(reason)); }
    finally { setBusy(false); }
  };
  const changeRole = async (role: Role) => {
    const target = loadedSpace();
    if (!target || target !== space()) return;
    setBusy(true);
    try {
      const result = await window.watane.call('owner.enable-role', { space: target, identity: role.identity, name: role.name, enabled: !role.enabled });
      if ('err' in result) throw new Error(result.err);
      await refresh();
    } catch (reason) { setError(String(reason)); }
    finally { setBusy(false); }
  };
  onMount(() => { void refresh(); window.watane.on(event => { if (event.type === 'changed') void refresh(); }); });
  return <main>
    <header><p class="eyebrow">Attitudes / owner review</p><h1>Confirm drafts</h1><p>Agent proposals count as yours only after you confirm them.</p></header>
    <section class="controls"><label for="space">Space</label><input id="space" value={space()} onInput={event => setSpace(event.currentTarget.value)} /><button onClick={() => void refresh()}>Show drafts</button></section>
    <Show when={loadedSpace() !== space()}><p role="status">Show drafts to load this space before taking action.</p></Show>
    <Show when={error()}><p role="alert" class="error">{error()}</p></Show>
    <Show when={drafts().length === 0}><p class="empty">No pending drafts in this space.</p></Show>
    <section aria-labelledby="access-title"><h2 id="access-title">Capability access</h2><p>Approval and withdrawal apply only to the space shown above. Removing a declaration revokes its approvals in every space. A declaration gives no access until you approve it.</p>
      <For each={access()}>{row => <article><h3>{row.identity}</h3>
        <p class="eyebrow">Read kinds</p><For each={row['declared-reads']}>{kind => <label class="choice"><input type="checkbox" checked={(selected()[row.identity]?.reads ?? []).includes(kind)} onChange={() => toggle(row.identity, 'reads', kind)} />{kind}</label>}</For>
        <p class="eyebrow">Write kinds</p><For each={row['declared-writes']}>{kind => <label class="choice"><input type="checkbox" checked={(selected()[row.identity]?.writes ?? []).includes(kind)} onChange={() => toggle(row.identity, 'writes', kind)} />{kind}</label>}</For>
        <div class="actions"><button disabled={busy() || loadedSpace() !== space()} onClick={() => void changeAccess(row.identity, 'approve')}>Approve selected</button><button disabled={busy() || loadedSpace() !== space()} class="secondary" onClick={() => void changeAccess(row.identity, 'withdraw')}>Withdraw</button><button disabled={busy() || loadedSpace() !== space()} class="secondary" onClick={() => void changeAccess(row.identity, 'remove')}>Remove declaration</button></div>
      </article>}</For>
    </section>
    <section aria-labelledby="roles-title"><h2 id="roles-title">Agent roles</h2><p>Enable a role for this space to allow it to take work and produce its stated or draft output.</p>
      <For each={roles()}>{role => <article><h3>{role.name}</h3><p>{role.identity} · {role.profile}</p><p>Worklist: {role.worklist} · {role['item-kind']} → {role['output-kind']} · {role.basis} · {role.mode}</p><button disabled={busy() || loadedSpace() !== space()} onClick={() => void changeRole(role)}>{role.enabled ? 'Disable role' : 'Enable role'}</button></article>}</For>
    </section>
    <h2>Pending drafts</h2><AttitudeTable rows={drafts().map(draft => ({ subject: draft.subject, author: draft.author, voice: draft.voice, basis: draft.basis, state: "draft", provenance: `${draft.prov.capability}: ${draft.prov.source}` }))} /><ul><For each={drafts()}>{draft => <li><article>
      <p class="eyebrow">Agent-assisted proposal</p><AuthorVoice author={draft.author} voice={draft.voice} /><h2>{draft.kind}</h2>
      <dl><dt>Subject</dt><dd><Subject id={draft.subject} title={draft.subject} /></dd><dt>Basis</dt><dd>{draft.basis}</dd><dt>Proposed for</dt><dd>{draft.author}</dd><dt>Source</dt><dd><Provenance capability={draft.prov.capability} source={draft.prov.source} /></dd></dl>
      <label for={`value-${draft.id}`}>Value (hex bytes)</label><textarea id={`value-${draft.id}`} rows={2} value={displayValue(draft.value)} onInput={event => setEdits({ ...edits(), [draft.id]: event.currentTarget.value })} />
      <div class="actions"><button disabled={busy() || loadedSpace() !== space()} onClick={() => void decide(draft.id, 'confirm')}>Confirm</button><button disabled={busy() || loadedSpace() !== space()} class="secondary" onClick={() => void decide(draft.id, 'drop')}>Drop</button></div>
    </article></li>}</For></ul>
  </main>;
}
