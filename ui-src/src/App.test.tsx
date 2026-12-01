/** Byte editing validation for the owner page, owned by design/TECHNICAL.md section 6. */
import { expect, test } from 'vitest';
import { parseValue } from './value';
test('ac2 accepts edited bytes and rejects malformed values', () => {
  expect(parseValue('00 ff 2a')).toEqual([0, 255, 42]);
  expect(parseValue('0')).toBeNull();
  expect(parseValue('gg')).toBeNull();
});
