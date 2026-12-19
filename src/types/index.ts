export type ThemeMode = 'light' | 'dark' | 'system';
export type PaletteId = 'rose' | 'violet' | 'blue' | 'green' | 'orange' | 'slate';
export type OutputFormat = string;
export type ItemType = 'note' | 'code' | 'ai_analysis' | 'file' | 'screenshot';
export type Language = 'fr' | 'en';

export interface EngineRef {
  engineType: 'cli' | 'api';
  engineId: string;
  model: string;
}

export interface CliEngineConfig {
  id: string;
  name: string;
  command: string;
  argsTemplate: string[];
  useStdin: boolean;
  selectedModel: string;
  enabled: boolean;
}

export interface CliEngineStatus {
  id: string;
  name: string;
  command: string;
  installed: boolean;
  resolvedPath: string | null;
  enabled: boolean;
}

export interface ApiProviderConfig {
  id: string;
  name: string;
  category: 'cloud' | 'aggregator' | 'local';
  adapter: 'openai_compat' | 'anthropic' | 'google_gemini' | 'ollama';
  baseUrl: string;
  defaultModel: string;
  selectedModel: string;
  supportsVision: boolean;
  requiresKey: boolean;
  enabled: boolean;
}

export interface ApiProviderStatus {
  config: ApiProviderConfig;
  hasKey: boolean;
}

export interface AppSettings {
  language: Language;
  onboardingCompleted: boolean;
  themeMode: ThemeMode;
  primaryColor: PaletteId;
  secondaryColor: PaletteId;
  longPressThresholdMs: number;
  pasteDelayMs: number;
  overlayShortcut: string;
  includeScreenshots: boolean;
  autoOpenAnnotationEditor: boolean;
  autoStructureBeforePaste: boolean;
  outputFormat: OutputFormat;
  structuringSystemPrompt: string;
  primaryEngine: EngineRef | null;
  structuringEngine: EngineRef | null;
  fallbackEngine: EngineRef | null;
  monthlyTokenQuota: number;
  cliConfigs: CliEngineConfig[];
  apiConfigs: ApiProviderConfig[];
}

export interface Basket {
  id: string;
  title: string;
  prompt: string;
  structuredContent: string | null;
  activeView: 'raw' | 'structured';
  isActive: boolean;
  createdAt: string;
  updatedAt: string;
  syncVersion: number;
}

export interface BasketItem {
  id: string;
  basketId: string;
  itemType: ItemType;
  title: string;
  content: string;
  sourceTag: string | null;
  filePath: string | null;
  originalImagePath: string | null;
  annotatedImagePath: string | null;
  annotationsJson: string | null;
  caption: string | null;
  sortOrder: number;
  createdAt: string;
  updatedAt: string;
  syncVersion: number;
}

export interface BasketWithItems {
  basket: Basket;
  items: BasketItem[];
}

export interface Template {
  id: string;
  name: string;
  category: 'prompt' | 'structuring';
  content: string;
  createdAt: string;
  updatedAt: string;
  syncVersion: number;
}

export interface ExecutionRecord {
  id: string;
  basketId: string | null;
  mode: 'structure' | 'execute';
  engineType: string;
  engineId: string;
  model: string;
  fallbackUsed: boolean;
  promptPreview: string;
  outputContent: string;
  status: 'success' | 'error';
  errorMessage: string | null;
  estimatedTokens: number;
  inputTokens: number;
  outputTokens: number;
  costUsd: number;
  durationMs: number;
  createdAt: string;
}

export interface ProviderCostBreakdown {
  engineType: string;
  engineId: string;
  providerName: string;
  requests: number;
  inputTokens: number;
  outputTokens: number;
  totalTokens: number;
  totalCostUsd: number;
  monthCostUsd: number;
}

export interface ModelCostBreakdown {
  engineType: string;
  engineId: string;
  providerName: string;
  model: string;
  requests: number;
  inputTokens: number;
  outputTokens: number;
  totalTokens: number;
  totalCostUsd: number;
  monthCostUsd: number;
}

export interface UsageSummary {
  todayRequests: number;
  todayTokens: number;
  todayCostUsd: number;
  monthRequests: number;
  monthTokens: number;
  monthCostUsd: number;
  totalRequests: number;
  totalTokens: number;
  totalCostUsd: number;
  monthlyQuota: number;
  byProvider: ProviderCostBreakdown[];
  byModel: ModelCostBreakdown[];
}

export interface CaptureRegion {
  x: number;
  y: number;
  width: number;
  height: number;
}

export interface PendingCaptureInfo {
  imageDataUrl: string;
  width: number;
  height: number;
}

export interface ToastPayload {
  title: string;
  subtitle?: string | null;
  kind: 'info' | 'success' | 'warning' | 'error';
}

export interface AiStreamEvent {
  requestId: string;
  mode: 'structure' | 'execute';
  chunk: string;
  done: boolean;
  error: string | null;
  engineLabel: string | null;
  fallbackUsed: boolean;
}

export interface EngineTestResult {
  ok: boolean;
  message: string;
  latencyMs: number;
}
