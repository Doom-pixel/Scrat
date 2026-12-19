import { describe, expect, it } from 'vitest';
import { formatCompactTokens, formatUsd } from '../lib/cost';

describe('Cost formatting utilities', () => {
  it('formats USD amounts across micro, small, and standard ranges', () => {
    expect(formatUsd(0)).toBe('$0.00');
    expect(formatUsd(-1)).toBe('$0.00');
    expect(formatUsd(0.00001)).toBe('<$0.0001');
    expect(formatUsd(0.0042)).toBe('$0.0042');
    expect(formatUsd(0.1234)).toBe('$0.123');
    expect(formatUsd(1.5)).toBe('$1.50');
    expect(formatUsd(12.345)).toBe('$12.35');
  });

  it('formats token counts compactly', () => {
    expect(formatCompactTokens(0)).toBe('0');
    expect(formatCompactTokens(420)).toBe('420');
    expect(formatCompactTokens(1500)).toBe('1.5k');
    expect(formatCompactTokens(1_250_000)).toBe('1.25M');
  });
});
