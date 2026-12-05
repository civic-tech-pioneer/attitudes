/** S384 worklist claim behavior, owned by design/TECHNICAL.md section 6. */
// @vitest-environment jsdom
import { afterEach, expect, test, vi } from 'vitest';
import { createSignal } from 'solid-js';
import { render } from 'solid-js/web';
import { Worklist, type WorkItem } from './kit';

afterEach(() => { vi.useRealTimers(); document.body.replaceChildren(); });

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

test('ac3_F_SHW_5_failed_claim_stays_visible_with_error', async () => {
  const host = document.createElement('div'); document.body.append(host);
  const dispose = render(() => <Worklist items={[{ id: 'item:1', subject: 'Release', need: 'Review', reason: 'Unrated', priority: 3 }]}
    onTake={async () => { throw new Error('already_claimed'); }} />, host);
  host.querySelector('button')!.click();
  await vi.waitFor(() => expect(host.querySelector('[role="alert"]')?.textContent).toContain('already_claimed'));
  expect(host.textContent).toContain('Release');
  dispose();
});
