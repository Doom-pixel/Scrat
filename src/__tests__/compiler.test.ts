import { describe, expect, it } from 'vitest';
import { compileBasket } from '../lib/compiler';
import type { BasketItem } from '../types';

const baseItem = (overrides: Partial<BasketItem>): BasketItem => ({
  id: '1',
  basketId: 'b1',
  itemType: 'note',
  title: 'Item',
  content: '',
  sourceTag: null,
  filePath: null,
  originalImagePath: null,
  annotatedImagePath: null,
  annotationsJson: null,
  caption: null,
  sortOrder: 0,
  createdAt: '2026-01-01T00:00:00Z',
  updatedAt: '2026-01-01T00:00:00Z',
  syncVersion: 1,
  ...overrides,
});

describe('Basket Context Compiler', () => {
  const items: BasketItem[] = [
    baseItem({ id: '1', itemType: 'note', title: 'Contexte', content: 'Bug au login' }),
    baseItem({ id: '2', itemType: 'code', title: 'auth.ts', content: 'const ok = false;' }),
    baseItem({
      id: '3',
      itemType: 'ai_analysis',
      title: 'Hypothèse',
      sourceTag: 'Claude',
      content: 'Vérifier le cookie',
    }),
    baseItem({ id: '4', itemType: 'file', title: 'config.json', filePath: 'src/config.json' }),
    baseItem({ id: '5', itemType: 'screenshot', title: 'Capture', caption: 'Bouton bloqué' }),
  ];

  it('compiles cleanly into Markdown', () => {
    const out = compileBasket({ prompt: 'Corrige ce bug' }, items, 'Markdown');
    expect(out).toContain('Corrige ce bug');
    expect(out).toContain('### Contexte');
    expect(out).toContain('```\nconst ok = false;\n```');
    expect(out).toContain('### Hypothèse (Source : Claude)');
    expect(out).toContain('### Fichier : `src/config.json`');
    expect(out).toContain('[Capture #1 — Bouton bloqué]');
  });

  it('compiles cleanly into XML with escaped attributes', () => {
    const out = compileBasket({ prompt: 'A < B & C' }, items, 'XML');
    expect(out).toContain('<scrat_context>');
    expect(out).toContain('<prompt>A &lt; B &amp; C</prompt>');
    expect(out).toContain('<ai_analysis source="Claude" title="Hypothèse">Vérifier le cookie</ai_analysis>');
    expect(out).toContain('<screenshot index="1" caption="Bouton bloqué" />');
    expect(out).toContain('</scrat_context>');
  });

  it('compiles cleanly into JSON and plain text', () => {
    const jsonOut = JSON.parse(compileBasket({ prompt: 'Test' }, items, 'json'));
    expect(jsonOut.prompt).toBe('Test');
    expect(jsonOut.items).toHaveLength(5);

    const plainOut = compileBasket({ prompt: 'Test' }, items, 'Texte brut');
    expect(plainOut).toContain('Contexte :\nBug au login');
    expect(plainOut).toContain('[Capture #1 : Bouton bloqué]');
  });
});
