/** Owner draft review and confirmation, owned by design/TECHNICAL.md sections 6–7. */
import { createSignal, For, onMount, Show } from 'solid-js';
import { parseValue } from './value';

type Draft = { id: string; space: string; subject: string; kind: string; value: number[]; author: string; voice: string; prov: { capability: string; source: string } };
type Result<T> = { ok: T } | { err: string };
type Watane = { call: (name: string, args: unknown) => Promise<Result<unknown>>; on: (handler: (event: { type: string }) => void) => void };
declare global { interface Window { watane: Watane } }

const displayValue = (value: number[]) => value.map(n => n.toString(16).padStart(2, '0')).join(' ');


export default function App() {
  const [space, setSpace] = createSignal('default');
  const [drafts, setDrafts] = createSignal<Draft[]>([]);
  const [edits, setEdits] = createSignal<Record<string, string>>({});
  const [error, setError] = createSignal('');
  const [busy, setBusy] = createSignal(false);

  const refresh = async () => {
    try {
      const result = await window.watane.call('api.drafts', { space: space() });
      if ('err' in result) throw new Error(result.err);
      setDrafts(result.ok as Draft[]);
      setError('');
    } catch (reason) { setError(String(reason)); }
  };
  const decide = async (id: string, action: 'confirm' | 'drop') => {
    const edit = edits()[id];
    const value = edit === undefined ? null : parseValue(edit);
    if (action === 'confirm' && edit !== undefined && value === null) { setError('Enter bytes as two hex digits separated by spaces.'); return; }
    setBusy(true);
    try {
      const result = await window.watane.call('owner.confirm', { space: space(), decisions: [{ id, action, value: action === 'confirm' ? value : null }] });
      if ('err' in result) throw new Error(result.err);
      await refresh();
    } catch (reason) { setError(String(reason)); }
    finally { setBusy(false); }
  };
  onMount(() => { void refresh(); window.watane.on(event => { if (event.type === 'changed') void refresh(); }); });
  return <main>
    <header><p class="eyebrow">Attitudes / owner review</p><h1>Confirm drafts</h1><p>Agent proposals count as yours only after you confirm them.</p></header>
    <section class="controls"><label for="space">Space</label><input id="space" value={space()} onInput={event => setSpace(event.currentTarget.value)} /><button onClick={() => void refresh()}>Show drafts</button></section>
    <Show when={error()}><p role="alert" class="error">{error()}</p></Show>
    <Show when={drafts().length === 0}><p class="empty">No pending drafts in this space.</p></Show>
    <ul><For each={drafts()}>{draft => <li><article>
      <p class="eyebrow">Agent-assisted proposal · {draft.voice}</p><h2>{draft.kind}</h2>
      <dl><dt>Subject</dt><dd>{draft.subject}</dd><dt>Proposed for</dt><dd>{draft.author}</dd><dt>Source</dt><dd>{draft.prov.capability}: {draft.prov.source}</dd></dl>
      <label for={`value-${draft.id}`}>Value (hex bytes)</label><textarea id={`value-${draft.id}`} rows={2} value={displayValue(draft.value)} onInput={event => setEdits({ ...edits(), [draft.id]: event.currentTarget.value })} />
      <div class="actions"><button disabled={busy()} onClick={() => void decide(draft.id, 'confirm')}>Confirm</button><button disabled={busy()} class="secondary" onClick={() => void decide(draft.id, 'drop')}>Drop</button></div>
    </article></li>}</For></ul>
  </main>;
}
