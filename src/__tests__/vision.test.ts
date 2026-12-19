import { describe, expect, it } from 'vitest';
import { DEFAULT_API_PROVIDERS, DEFAULT_CLI_ENGINES } from '../constants/providers';
import { DEFAULT_THEME_CONFIG } from '../constants/theme';
import { checkEngineVisionSupport, isModelNameTextOnly } from '../lib/vision';
import type { AppSettings } from '../types';

const baseSettings: AppSettings = {
  language: 'fr',
  onboardingCompleted: true,
  themeMode: DEFAULT_THEME_CONFIG.themeMode,
  primaryColor: DEFAULT_THEME_CONFIG.primaryColor,
  secondaryColor: DEFAULT_THEME_CONFIG.secondaryColor,
  longPressThresholdMs: 1000,
  pasteDelayMs: 130,
  overlayShortcut: 'Alt+Space',
  includeScreenshots: true,
  autoOpenAnnotationEditor: false,
  autoStructureBeforePaste: false,
  outputFormat: 'Markdown',
  structuringSystemPrompt: '',
  primaryEngine: null,
  structuringEngine: null,
  fallbackEngine: null,
  monthlyTokenQuota: 0,
  cliConfigs: DEFAULT_CLI_ENGINES,
  apiConfigs: DEFAULT_API_PROVIDERS,
};

describe('Vision / Image Support Detection', () => {
  it('flags CLI engines as text/caption only', () => {
    const res = checkEngineVisionSupport(baseSettings, {
      engineType: 'cli',
      engineId: 'opencode',
      model: 'opencode/nemotron-3.5-super-vl-free',
    });
    expect(res).toEqual({ supported: false, reason: 'cli_text_only' });
  });

  it('flags providers without vision support (e.g., Groq, Cerebras)', () => {
    for (const id of ['groq', 'cerebras']) {
      const res = checkEngineVisionSupport(baseSettings, {
        engineType: 'api',
        engineId: id,
        model: '',
      });
      expect(res).toEqual({ supported: false, reason: 'provider_no_vision' });
    }
  });

  it('flags text-only models even on vision-capable API providers', () => {
    expect(isModelNameTextOnly('deepseek/deepseek-coder')).toBe(true);
    expect(isModelNameTextOnly('deepseek/deepseek-r1')).toBe(true);
    expect(isModelNameTextOnly('qwen2.5-coder:7b')).toBe(true);

    const res = checkEngineVisionSupport(
      baseSettings,
      { engineType: 'api', engineId: 'openrouter', model: 'deepseek/deepseek-coder' },
      'deepseek/deepseek-coder'
    );
    expect(res).toEqual({ supported: false, reason: 'model_text_only' });
  });

  it('accepts multimodal vision models on vision-capable API providers', () => {
    for (const [providerId, model] of [
      ['openai', 'gpt-4o-mini'],
      ['anthropic', 'claude-sonnet-4-20250514'],
      ['google_gemini', 'gemini-2.5-flash'],
      ['deepseek', 'deepseek-chat'],
      ['deepseek', 'deepseek-flash'],
      ['deepseek', 'deepseek-v4'],
      ['openrouter', 'opencode/nemotron-3.5-super-vl-free'],
    ]) {
      const res = checkEngineVisionSupport(
        baseSettings,
        { engineType: 'api', engineId: providerId, model },
        model
      );
      expect(res).toEqual({ supported: true, reason: null });
    }
  });
});
