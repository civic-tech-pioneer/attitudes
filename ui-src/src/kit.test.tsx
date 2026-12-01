/** Shared kit acceptance tests, owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { expect, test } from 'vitest';
import { render } from 'solid-js/web';
import { AttitudeTable, AuthorVoice, InsideView, LensSwitch, Provenance, Subject, VoiceMark, Worklist } from './kit';

test('ac1 kit exposes subjects, voices, lenses, work, provenance, attitudes and inside view', () => {
  const host = document.createElement('div');
  document.body.append(host);
  const dispose = render(() => <><Subject id="item:1" title="Release" /><AuthorVoice author="Alice" voice="agent:rater" />
    <LensSwitch voices="both" basis="both" onChange={() => {}} />
    <Worklist items={[{ subject: 'Release', need: 'Review', reason: 'Unrated', priority: 900 }]} onTake={() => {}} />
    <Provenance capability="rating" source="note 1" voice="agent:rater" /><VoiceMark voice="person:alice" />
    <AttitudeTable rows={[{ subject: 'Release', author: 'Alice', voice: 'agent:rater', basis: 'assessment', state: 'draft', provenance: 'rating: note 1' }]} />
    <InsideView nodes={[{ id: 'mean', label: 'Mean', reads: ['rating'] }]} /></>, host);
  expect(host.textContent).toContain('Release');
  expect(host.textContent).toContain('Agent voice');
  expect(host.textContent).toContain('Unrated');
  expect(host.textContent).toContain('Mean');
  expect(host.querySelector('table')).not.toBeNull();
  expect(host.querySelector('.kit-voice-mark-agent')).not.toBeNull();
  expect(host.querySelector('.kit-voice-mark-person')).not.toBeNull();
  dispose();
});
