import type { AppSettings, EngineRef } from '../types';

export type VisionUnsupportedReason =
  | 'cli_text_only'
  | 'provider_no_vision'
  | 'model_text_only';

export interface VisionCheckResult {
  supported: boolean;
  reason: VisionUnsupportedReason | null;
}

const VISION_POSITIVE_TOKENS = [
  '-vl',
  'vision',
  'multimodal',
  'pixtral',
  'llava',
  'gpt-4o',
  'gpt-4.1',
  'gpt-5',
  'claude-',
  'sonnet',
  'opus',
  'haiku',
  'llama-4',
  'grok-3',
  'grok-4',
  'deepseek-flash',
  'deepseek-v4',
];

const TEXT_ONLY_TOKENS = [
  'deepseek-coder',
  'deepseek-v2',
  'deepseek-r1',
  'codestral',
  'devstral',
  'coder',
  'llama-3.1',
  'llama-3.3',
  'llama3.1',
  'llama3.3',
  'o1-mini',
  'o3-mini',
  'gpt-3.5',
  'mistral-nemo',
  'mixtral',
  'gemma-2',
  'phi-3',
  'phi-4-mini',
  'command-r',
  'big-pickle',
  'nemotron',
  'tts',
  'whisper',
  'embedding',
];

export function isModelNameTextOnly(modelName: string): boolean {
  const norm = modelName.trim().toLowerCase();
  if (!norm) return false;

  if (norm.includes('gemini') && !norm.includes('tts')) {
    return false;
  }

  if (VISION_POSITIVE_TOKENS.some((tok) => norm.includes(tok))) {
    return false;
  }

  return TEXT_ONLY_TOKENS.some((tok) => norm.includes(tok));
}

export function checkEngineVisionSupport(
  settings: AppSettings,
  engineRef: EngineRef | null,
  modelName?: string
): VisionCheckResult {
  if (!engineRef) {
    return { supported: true, reason: null };
  }

  if (engineRef.engineType === 'cli') {
    return { supported: false, reason: 'cli_text_only' };
  }

  const provider = settings.apiConfigs.find((a) => a.id === engineRef.engineId);
  if (!provider) {
    return { supported: true, reason: null };
  }

  if (!provider.supportsVision) {
    return { supported: false, reason: 'provider_no_vision' };
  }

  const resolvedModel =
    modelName?.trim() ||
    engineRef.model.trim() ||
    provider.selectedModel.trim() ||
    provider.defaultModel.trim();

  if (isModelNameTextOnly(resolvedModel)) {
    return { supported: false, reason: 'model_text_only' };
  }

  return { supported: true, reason: null };
}
