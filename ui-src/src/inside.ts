/** The attitude layer's own aggregates for the attitudes page's inside view and attitude list, owned by design/TECHNICAL.md section 6 ("Inside view"). */
import type { AggregateNode, AttitudeRow, Lens } from './kit';

export type Attitude = { id: string; space: string; author: string; voice: string; subject: string; kind: string; value: number[]; basis: string; prov: { capability: string; source: string }; namedMod?: string | null; seq: number; state: string };

export const kindLabel = (kind: string) => kind.includes('#') ? kind.slice(kind.lastIndexOf('#') + 1) : kind;
/** The capability identity that owns a canonical kind `<identity>#<name>`; a kind without `#` has no owner. */
export const kindOwner = (kind: string) => kind.includes('#') ? kind.slice(0, kind.indexOf('#')) : 'no owner';
export const lensName = (lens: Lens) => `${lens.voices === 'both' ? 'people and agents' : lens.voices === 'people-first' ? 'people first' : lens.voices}, ${lens.basis === 'both' ? 'opinions and assessments' : `${lens.basis}s`}`;

/** The attitudes a lens counts: people (voice not `agent:`), agents, or both; opinions, assessments, or both. */
export function lensFilter(rows: Attitude[], lens: Lens): Attitude[] {
  return rows.filter(row => (lens.voices === 'both' || lens.voices === 'people-first' || (lens.voices === 'agents') === row.voice.startsWith('agent:'))
    && (lens.basis === 'both' || row.basis === lens.basis));
}

/** Per kind: the count of current stated attitudes under the lens. Per owning capability: the sum over its kind nodes.
    The space: the sum over the capability nodes. Nodes exist for every kind with a current attitude, whatever the lens. */
export function spaceGraph(attitudes: Attitude[], lens: Lens, previous: Record<string, number>): { nodes: AggregateNode[]; behind: Record<string, Attitude[]> } {
  const counted = lensFilter(attitudes, lens);
  const kinds = [...new Set(attitudes.map(row => row.kind))].sort();
  const owners = [...new Set(kinds.map(kindOwner))].sort();
  const behind: Record<string, Attitude[]> = {};
  const nodes: AggregateNode[] = [];
  const add = (id: string, label: string, reads: string[], rows: Attitude[], note: string) => {
    behind[id] = rows;
    nodes.push({ id, label, reads, value: rows.length, previous: previous[id], note });
  };
  for (const kind of kinds) add(`kind:${kind}`, kindLabel(kind), [kind], counted.filter(row => row.kind === kind), 'count');
  for (const owner of owners) {
    const own = kinds.filter(kind => kindOwner(kind) === owner);
    add(`cap:${owner}`, owner, own.map(kind => `kind:${kind}`), counted.filter(row => own.includes(row.kind)), 'sum');
  }
  add('space', 'Space', owners.map(owner => `cap:${owner}`), counted, 'sum');
  return { nodes, behind };
}

export function attitudeRows(rows: Attitude[], titles: Record<string, string>): AttitudeRow[] {
  return rows.map(row => ({ subject: titles[row.subject] ?? row.subject, author: row.author, voice: row.voice, basis: row.basis,
    state: row.state, provenance: `${row.prov.capability}: ${row.prov.source}` }));
}
