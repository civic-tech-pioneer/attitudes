/** Dev-only gallery of the kit's views over fixture data, for scripts/screens.py; never built into ui/. Owned by design/TECHNICAL.md section 6. */
import { createSignal } from 'solid-js';
import { render } from 'solid-js/web';
import { AggregateValue, AttitudeTable, InsideView, Legend, LensSwitch, Worklist, type AttitudeRow, type Lens } from './kit';
import './styles.css';

function Gallery() {
  const [lens, setLens] = createSignal<Lens>({ voices: 'both', basis: 'both' });
  const [picked, setPicked] = createSignal('mean');
  const rows: AttitudeRow[] = [
    { subject: 'Release 4.2', author: 'Ada Ito', voice: 'self', basis: 'opinion', state: 'stated', provenance: 'rating: page' },
    { subject: 'Release 4.2', author: 'local/rating', voice: 'agent:local/rating/rater/careful', basis: 'assessment', state: 'stated', provenance: 'rating: session:mock-1' },
  ];
  return <main>
    <header><p class="eyebrow">Attitudes / kit</p><h1>Kit views</h1><p>The shared kit over fixture data, in Drift.</p></header>
    <section id="legend"><h2>Legend</h2><Legend entries={[{ term: 'Split', meaning: 'People and agents disagree by more than two points.', mark: <span class="kit-split">Split</span> }]} /></section>
    <section id="value"><h2>Aggregate value</h2><AggregateValue label="Mean urgency" value={6.5} previous={4} rows={rows} /></section>
    <section id="table"><h2>Attitude table</h2><AttitudeTable sortable rows={[
      { subject: 'Release 4.2', author: 'Ada Ito', voice: 'self', basis: 'opinion', state: 'stated', provenance: 'rating: page', history: 'superseded 1' },
      { subject: 'Release 4.2', author: 'local/rating', voice: 'agent:local/rating/rater/careful', basis: 'assessment', state: 'draft', provenance: 'rating: session:mock-1' },
      { subject: 'Bridge plan', author: 'Bo Lind', voice: 'self', basis: 'assessment', state: 'retracted', provenance: 'ranking: page' },
    ]} /><p><span class="kit-split">Split 3 to 2</span></p></section>
    <section id="lens"><h2>Lens</h2><LensSwitch {...lens()} onChange={setLens} /></section>
    <section id="worklist"><Worklist items={[
      { subject: 'Release 4.2', need: 'Rate', reason: 'Two people disagree; no assessment yet.', priority: 920 },
      { subject: 'Bridge plan', need: 'Review draft', reason: 'An agent drafted a ranking for you.', priority: 610 },
    ]} onTake={() => {}} /></section>
    <section id="inside"><InsideView selected={picked()} onSelect={setPicked} nodes={[
      { id: 'votes', label: 'Votes', reads: ['rating/score'], value: 5 },
      { id: 'mean', label: 'Mean', reads: ['votes'], value: 6.5, previous: 4 },
      { id: 'split', label: 'Split', reads: ['votes', 'mean'], value: 1 },
    ]} /></section>
  </main>;
}
render(() => <Gallery />, document.getElementById('root')!);
