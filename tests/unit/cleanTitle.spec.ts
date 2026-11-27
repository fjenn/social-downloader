import { describe, expect, it } from 'vitest';
import { cleanTitle } from '../../src/helpers/title';

describe('cleanTitle', () => {
  it('drops site suffix and engagement counters', () => {
    expect(cleanTitle('MathWorks | 127 likes · 1 comment | LinkedIn', 'LinkedIn')).toBe('MathWorks');
  });

  it('keeps normal titles with pipes', () => {
    expect(cleanTitle('GRAND FINAL - eUnited vs 100 Thieves | Call of Duty 2019', 'Twitch'))
      .toBe('GRAND FINAL - eUnited vs 100 Thieves | Call of Duty 2019');
  });

  it('never returns an empty title', () => {
    expect(cleanTitle('LinkedIn', 'LinkedIn')).toBe('LinkedIn');
  });
});
