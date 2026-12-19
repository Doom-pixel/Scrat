import { describe, expect, it } from 'vitest';
import {
  applyTheme,
  DEFAULT_THEME_CONFIG,
  hexToRgbString,
  PALETTE_LIST,
  PALETTES,
} from '../constants/theme';

describe('Scrat Dynamic Theme System', () => {
  it('defines all 6 calibrated palettes with light and dark variants', () => {
    expect(PALETTE_LIST).toHaveLength(6);
    expect(PALETTES.rose.light).toBe('#DB2777');
    expect(PALETTES.rose.dark).toBe('#F472B6');
    expect(PALETTES.violet.light).toBe('#7C3AED');
    expect(PALETTES.violet.dark).toBe('#A78BFA');
    expect(PALETTES.blue.light).toBe('#2563EB');
    expect(PALETTES.blue.dark).toBe('#60A5FA');
    expect(PALETTES.green.light).toBe('#059669');
    expect(PALETTES.green.dark).toBe('#34D399');
    expect(PALETTES.orange.light).toBe('#EA580C');
    expect(PALETTES.orange.dark).toBe('#FB923C');
    expect(PALETTES.slate.light).toBe('#27272A');
    expect(PALETTES.slate.dark).toBe('#A1A1AA');
  });

  it('uses Dark mode, Green primary and Dark Slate secondary by default', () => {
    expect(DEFAULT_THEME_CONFIG.themeMode).toBe('dark');
    expect(DEFAULT_THEME_CONFIG.primaryColor).toBe('green');
    expect(DEFAULT_THEME_CONFIG.secondaryColor).toBe('slate');
  });

  it('applies CSS variables and dark class cleanly', () => {
    const dark = applyTheme('dark', 'green', 'slate');
    expect(dark.isDark).toBe(true);
    expect(dark.primaryHex).toBe('#34D399');
    expect(dark.secondaryHex).toBe('#A1A1AA');
    expect(document.documentElement.classList.contains('dark')).toBe(true);
    expect(document.documentElement.style.getPropertyValue('--scrat-primary')).toBe('#34D399');
    expect(document.documentElement.style.getPropertyValue('--scrat-secondary-rgb')).toBe(
      hexToRgbString('#A1A1AA')
    );

    const light = applyTheme('light', 'green', 'slate');
    expect(light.isDark).toBe(false);
    expect(light.primaryHex).toBe('#059669');
    expect(light.secondaryHex).toBe('#27272A');
    expect(document.documentElement.classList.contains('dark')).toBe(false);
  });
});
