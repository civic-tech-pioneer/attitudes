/** S315 graph text overflow regression; design/TECHNICAL.md section 6. */
import { expect, test } from 'vitest';
import css from './kit/tokens.css?raw';

const rule = (selector: string) => [...css.matchAll(/([^{}]+)\{([^}]*)\}/g)]
  .filter(match => match[1].split(',').map(part => part.trim()).includes(selector))
  .map(match => match[2]).join(';');

test('ac1 F-SHW-6 F-SHW-8 node text truncates instead of breaking a token', () => {
  for (const selector of ['.kit-node-label', '.kit-node-reads', '.kit-node-note', '.kit-input > span:last-child']) {
    expect(rule(selector)).toMatch(/white-space:\s*nowrap/);
    expect(rule(selector)).toMatch(/text-overflow:\s*ellipsis/);
    expect(rule(selector)).toMatch(/overflow:\s*hidden/);
  }
});
