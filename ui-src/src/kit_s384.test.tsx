/** S384 worklist claim behavior, owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { createSignal } from 'solid-js';
import { render } from 'solid-js/web';
import { Worklist, type WorkItem } from './kit';

afterEach(() => { vi.useRealTimers(); document.body.replaceChildren(); });

test('ac1_F_WRK_2_empty_worklist_explains_matching_role', () => {
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <Worklist items={[]} onTake={() => {}} emptyMessage="Enable a matching role to show this item in the worklist." />, host);
  expect(host.querySelector('aside > h2')?.textContent).toBe('Worklist');
  expect(host.querySelector('aside > p')?.textContent).toContain('Enable a matching role');
  dispose();
});

test('ac1_F_SHW_5_take_claims_in_place_and_reports_result', async () => {
  const taken: string[] = [];
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <Worklist items={[{ id: 'item:1', subject: 'Release', need: 'Review', reason: 'Unrated', priority: 3 }]}
    onTake={async item => { taken.push(item.id ?? ''); }} />, host);
  host.querySelector('button')!.click();
  await vi.waitFor(() => expect(host.textContent).toContain('Taken'));
  expect(taken).toEqual(['item:1']);
  expect(host.querySelector('aside')).not.toBeNull();
  dispose();
});

test('ac2_F_WRK_3_taken_row_reopens_after_expiry', async () => {
  vi.useFakeTimers(); vi.setSystemTime(1000);
  const host = document.createElement('div'); document.body.append(host);
  const [items, setItems] = createSignal<WorkItem[]>([{ id: 'item:1', subject: 'Release', need: 'Review', reason: 'Unrated', priority: 3, claim: { expires: 1100 } }]);
  const dispose = render(() => <Worklist items={items()} onTake={() => {}} />, host);
  expect(host.textContent).toContain('Taken');
  expect(host.querySelector('button')?.disabled).toBe(true);
  await vi.advanceTimersByTimeAsync(101);
  expect(host.querySelector('button')?.disabled).toBe(false);
  setItems([{ id: 'item:1', subject: 'Release', need: 'Review', reason: 'Unrated', priority: 3 }]);
  expect(host.textContent).toContain('Take item');
  dispose();
});

test('ac2_F_WRK_3_own_taken_status_clears_when_claim_lapses', async () => {
  vi.useFakeTimers(); vi.setSystemTime(1000);
  const host = document.createElement('div'); document.body.append(host);
  const row = { id: 'item:1', subject: 'Release', need: 'Review', reason: 'Unrated', priority: 3 };
  const [items, setItems] = createSignal<WorkItem[]>([row]);
  const dispose = render(() => <Worklist items={items()} onTake={async () => { setItems([{ ...row, claim: { expires: 1100 } }]); }} />, host);
  host.querySelector('button')!.click();
  await vi.advanceTimersByTimeAsync(0);
  expect(host.querySelector('[role="status"]')?.textContent).toBe('Taken');
  await vi.advanceTimersByTimeAsync(101);
  expect(host.querySelector('[role="status"]')).toBeNull();
  expect(host.querySelector('button')?.textContent).toBe('Take item');
  dispose();
});

test('ac3_F_SHW_5_failed_claim_stays_visible_with_error', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <Worklist items={[{ id: 'item:1', subject: 'Release', need: 'Review', reason: 'Unrated', priority: 3 }]}
    onTake={async () => { throw new Error('already_claimed'); }} />, host);
  host.querySelector('button')!.click();
  await vi.waitFor(() => expect(host.querySelector('[role="alert"]')?.textContent).toContain('already_claimed'));
  expect(host.textContent).toContain('Release');
  dispose();
});
