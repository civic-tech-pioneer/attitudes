/// <reference types="vite/client" />
/** Shared kit acceptance tests, owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { expect, test } from 'vitest';
import css from './kit/tokens.css?raw';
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

test('regress_S243_voice_column_keeps_words_in_attitude_table', () => {
  const tableRule = /\.kit-table-scroll\s+td:nth-child\(2\)\s*\{([^}]*)\}/.exec(css)?.[1] ?? '';
  expect(tableRule).toMatch(/min-width:\s*0/);
  expect(tableRule).toMatch(/overflow-wrap:\s*break-word/);
  expect(css.match(/\.kit-table-scroll\s+td[^}]*\}/g)?.join(' ')).not.toMatch(/overflow-wrap:\s*anywhere/);
  expect(css).toMatch(/@media \(min-width:\s*760px\).*table-layout:\s*fixed/);
});

test('s661_r1_P1_2_compact_voice_has_exact_label_and_does_not_shorten_short_keys', () => {
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <AuthorVoice author="Rating" voice="agent:abcdefghijklmnop/rating/reviewer/careful/for:qrstuvwxyzabcdef/triage" />, host);
  expect(host.querySelector('.kit-voice small')?.textContent).toBe('Rating (abcdefghijklmnop) agent · reviewer / careful for Triage (qrstuvwxyzabcdef)');
  dispose();
});

test('regress_S243_missing_provenance_voice_has_no_agent_mark', () => {
  const host = document.createElement('div');
  document.body.append(host);
  const dispose = render(() => <Provenance capability="rating" source="note 1" />, host);
  expect(host.querySelector('.kit-voice-mark-agent')).toBeNull();
  dispose();
});


test('regress_S243_voice_mark_named_for_screen_readers', () => {
  const host = document.createElement('div');
  document.body.append(host);
  const dispose = render(() => <><VoiceMark voice="agent:rater" /><AuthorVoice author="Alice" voice="agent:rater" /></>, host);
  expect(host.querySelector('[role="img"]')?.getAttribute('aria-label')).toBe('Agent voice');
  expect(host.querySelector('.kit-voice .kit-voice-mark')?.getAttribute('aria-hidden')).toBe('true');
  dispose();
});

test('s290_empty_voice_has_no_dangling_separator', () => {
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <AuthorVoice author="Alice" voice="" />, host);
  expect(host.querySelector('small')?.textContent).toBe('Person');
  dispose();
});

test('ac1_ac2_f_shw_9_shared_lens_switch_offers_people_first_and_preserves_it_across_basis_change', () => {
  const host = document.createElement('div'); document.body.append(host);
  let chosen: import('./kit').Lens = { voices: 'both', basis: 'both' };
  const dispose = render(() => <LensSwitch {...chosen} onChange={next => { chosen = next; }} />, host);
  const voices = host.querySelector<HTMLSelectElement>('select[aria-label="Voices"]')!;
  // F-SHW-9: the shared switch offers the named choice to every page using it.
  expect(Array.from(voices.options).map(option => option.textContent)).toContain('People first');
  voices.value = 'people-first'; voices.dispatchEvent(new Event('change', { bubbles: true }));
  expect(chosen).toEqual({ voices: 'people-first', basis: 'both' });
  dispose();
  const disposeAgain = render(() => <LensSwitch {...chosen} onChange={next => { chosen = next; }} />, host);
  const basis = host.querySelector<HTMLSelectElement>('select[aria-label="Basis"]')!;
  basis.value = 'opinion'; basis.dispatchEvent(new Event('change', { bubbles: true }));
  expect(chosen).toEqual({ voices: 'people-first', basis: 'opinion' });
  disposeAgain();
  const disposeThird = render(() => <LensSwitch {...chosen} onChange={next => { chosen = next; }} />, host);
  const voicesAgain = host.querySelector<HTMLSelectElement>('select[aria-label="Voices"]')!;
  voicesAgain.value = 'agents'; voicesAgain.dispatchEvent(new Event('change', { bubbles: true }));
  expect(chosen).toEqual({ voices: 'agents', basis: 'opinion' });
  disposeThird();
});
