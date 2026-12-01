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
  const voiceRule = /\.kit-voice\s*\{([^}]*)\}/.exec(css)?.[1] ?? '';
  const tableGuard = /\.kit-table-scroll[^{]*(td|\.kit-voice)[^{]*\{[^}]*min-width:\s*(?!0)/.test(css);
  expect(voiceRule.includes('overflow-wrap: anywhere') && !tableGuard).toBe(false);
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
