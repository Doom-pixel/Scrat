import { PaletteId, ThemeMode } from '../types';

export interface ColorPalette {
  id: PaletteId;
  labelFr: string;
  labelEn: string;
  light: string;
  dark: string;
}

export const PALETTES: Record<PaletteId, ColorPalette> = {
  rose: { id: 'rose', labelFr: 'Rose', labelEn: 'Rose', light: '#DB2777', dark: '#F472B6' },
  violet: { id: 'violet', labelFr: 'Violet', labelEn: 'Violet', light: '#7C3AED', dark: '#A78BFA' },
  blue: { id: 'blue', labelFr: 'Bleu', labelEn: 'Blue', light: '#2563EB', dark: '#60A5FA' },
  green: { id: 'green', labelFr: 'Vert', labelEn: 'Green', light: '#059669', dark: '#34D399' },
  orange: { id: 'orange', labelFr: 'Orange', labelEn: 'Orange', light: '#EA580C', dark: '#FB923C' },
  slate: { id: 'slate', labelFr: 'Gris sombre', labelEn: 'Dark Slate', light: '#27272A', dark: '#A1A1AA' },
};

export const PALETTE_LIST: ColorPalette[] = [
  PALETTES.green,
  PALETTES.slate,
  PALETTES.blue,
  PALETTES.violet,
  PALETTES.rose,
  PALETTES.orange,
];

export const DEFAULT_THEME_CONFIG = {
  themeMode: 'dark' as ThemeMode,
  primaryColor: 'green' as PaletteId,
  secondaryColor: 'slate' as PaletteId,
};

export function hexToRgbString(hex: string): string {
  const clean = hex.replace('#', '');
  const num = parseInt(clean, 16);
  const r = (num >> 16) & 255;
  const g = (num >> 8) & 255;
  const b = num & 255;
  return `${r}, ${g}, ${b}`;
}

export function resolveIsDark(mode: ThemeMode): boolean {
  if (mode === 'dark') return true;
  if (mode === 'light') return false;
  if (typeof window !== 'undefined' && typeof window.matchMedia === 'function') {
    return window.matchMedia('(prefers-color-scheme: dark)').matches;
  }
  return true;
}

export function applyTheme(
  mode: ThemeMode,
  primaryId: PaletteId,
  secondaryId: PaletteId
): { isDark: boolean; primaryHex: string; secondaryHex: string } {
  const isDark = resolveIsDark(mode);
  const primary = PALETTES[primaryId] ?? PALETTES.green;
  const secondary = PALETTES[secondaryId] ?? PALETTES.slate;

  const primaryHex = isDark ? primary.dark : primary.light;
  const secondaryHex = isDark ? secondary.dark : secondary.light;

  if (typeof document !== 'undefined') {
    const root = document.documentElement;
    root.classList.toggle('dark', isDark);

    root.style.setProperty('--scrat-primary', primaryHex);
    root.style.setProperty('--scrat-primary-rgb', hexToRgbString(primaryHex));
    root.style.setProperty('--scrat-secondary', secondaryHex);
    root.style.setProperty('--scrat-secondary-rgb', hexToRgbString(secondaryHex));

    root.style.setProperty('--scrat-bg-base', isDark ? '#131615' : '#F6F7F6');
    root.style.setProperty('--scrat-sidebar-bg', isDark ? '#161918' : '#EFEFEF');
    root.style.setProperty('--scrat-surface', isDark ? '#1B1F1E' : '#FFFFFF');
    root.style.setProperty('--scrat-surface-solid', isDark ? '#1B1F1E' : '#FFFFFF');
    root.style.setProperty(
      '--scrat-border',
      isDark ? 'rgba(255, 255, 255, 0.08)' : 'rgba(15, 23, 42, 0.09)'
    );
    root.style.setProperty('--scrat-text', isDark ? '#ECEDEC' : '#18181B');
    root.style.setProperty('--scrat-text-muted', isDark ? '#8E9693' : '#52525B');
    root.style.setProperty('--scrat-primary-fg', isDark ? '#0B1612' : '#FFFFFF');
  }

  return { isDark, primaryHex, secondaryHex };
}
