/** Dev-only gallery of the kit's views over fixture data, for scripts/screens.py; never built into ui/. Owned by design/TECHNICAL.md section 6. */
import { createSignal } from 'solid-js';
import { render } from 'solid-js/web';
import { AttitudeTable, InsideView, LensSwitch, Worklist, type Lens } from './kit';
import './styles.css';

function Gallery() {
  const [lens, setLens] = createSignal<Lens>({ voices: 'both', basis: 'both' });
  return <main>
    <header><p class="eyebrow">Attitudes / kit</p><h1>Kit views</h1><p>The shared kit over fixture data, in Drift.</p></header>
    <section id="table"><h2>Attitude table</h2><AttitudeTable rows={[
      { subject: 'Release 4.2', author: 'Ada Ito', voice: 'self', basis: 'opinion', state: 'stated', provenance: 'rating: page', history: 'superseded 1' },
      { subject: 'Release 4.2', author: 'local/rating', voice: 'agent:local/rating/rater/careful', basis: 'assessment', state: 'draft', provenance: 'rating: session:mock-1' },
      { subject: 'Bridge plan', author: 'Bo Lind', voice: 'self', basis: 'assessment', state: 'retracted', provenance: 'ranking: page' },
    ]} /><p><span class="kit-split">Split 3 to 2</span></p></section>
    <section id="lens"><h2>Lens</h2><LensSwitch {...lens()} onChange={setLens} /></section>
    <section id="worklist"><Worklist items={[
      { subject: 'Release 4.2', need: 'Rate', reason: 'Two people disagree; no assessment yet.', priority: 920 },
      { subject: 'Bridge plan', need: 'Review draft', reason: 'An agent drafted a ranking for you.', priority: 610 },
    ]} onTake={() => {}} /></section>
    <section id="inside"><InsideView nodes={[
      { id: 'votes', label: 'Votes', reads: ['rating/score'] },
      { id: 'mean', label: 'Mean', reads: ['votes'] },
      { id: 'split', label: 'Split', reads: ['votes', 'mean'] },
    ]} /></section>
  </main>;
}
render(() => <Gallery />, document.getElementById('root')!);
