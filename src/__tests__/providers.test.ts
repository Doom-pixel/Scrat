import { describe, expect, it } from 'vitest';
import { DEFAULT_API_PROVIDERS, DEFAULT_CLI_ENGINES } from '../constants/providers';

describe('AI Engines Registry', () => {
  it('registers all 6 local CLI subscription engines', () => {
    const ids = DEFAULT_CLI_ENGINES.map((c) => c.id);
    expect(ids).toEqual([
      'claude_code',
      'codex',
      'gemini_cli',
      'meta_muse',
      'opencode',
      'custom_cli',
    ]);
  });

  it('registers all 15 BYOK & local API providers', () => {
    const ids = DEFAULT_API_PROVIDERS.map((a) => a.id);
    expect(ids).toHaveLength(15);
    expect(ids).toEqual(
      expect.arrayContaining([
        'openai',
        'anthropic',
        'google_gemini',
        'meta_llama',
        'mistral',
        'xai',
        'deepseek',
        'openrouter',
        'groq',
        'cerebras',
        'together',
        'fireworks',
        'ollama',
        'lmstudio',
        'custom_openai',
      ])
    );

    const ollama = DEFAULT_API_PROVIDERS.find((p) => p.id === 'ollama');
    expect(ollama?.baseUrl).toBe('http://localhost:11434');
    expect(ollama?.requiresKey).toBe(false);

    const lmstudio = DEFAULT_API_PROVIDERS.find((p) => p.id === 'lmstudio');
    expect(lmstudio?.baseUrl).toBe('http://localhost:1234/v1');
    expect(lmstudio?.requiresKey).toBe(false);
  });
});
