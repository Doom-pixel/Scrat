import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type {
  ApiProviderStatus,
  AppSettings,
  Basket,
  BasketItem,
  BasketWithItems,
  CaptureRegion,
  CliEngineStatus,
  EngineTestResult,
  ExecutionRecord,
  PendingCaptureInfo,
  Template,
  UsageSummary,
} from '../types';

export function isTauriRuntime(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

export async function safeListen<T>(
  event: string,
  handler: (payload: T) => void
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    return () => {};
  }
  return listen<T>(event, (ev) => handler(ev.payload));
}

export const api = {
  // Basket
  getActiveBasket: () => invoke<BasketWithItems>('get_active_basket'),
  startNewChat: () => invoke<BasketWithItems>('start_new_chat'),
  updateActiveBasketMeta: (args: {
    prompt?: string;
    structuredContent?: string | null;
    activeView?: 'raw' | 'structured';
    title?: string;
  }) => invoke<BasketWithItems>('update_active_basket_meta', args),
  addBasketItem: (args: {
    itemType: string;
    title: string;
    content: string;
    sourceTag?: string | null;
    filePath?: string | null;
    caption?: string | null;
  }) => invoke<BasketItem>('add_basket_item', args),
  updateBasketItem: (args: {
    itemId: string;
    title?: string;
    content?: string;
    sourceTag?: string | null;
    caption?: string | null;
  }) => invoke<void>('update_basket_item', args),
  deleteBasketItem: (itemId: string) => invoke<void>('delete_basket_item', { itemId }),
  reorderBasketItems: (orderedIds: string[]) =>
    invoke<void>('reorder_basket_items', { orderedIds }),
  clearActiveBasket: () => invoke<BasketWithItems>('clear_active_basket'),

  // History
  saveActiveBasketSnapshot: (title: string) =>
    invoke<Basket>('save_active_basket_snapshot', { title }),
  listSavedBaskets: () => invoke<BasketWithItems[]>('list_saved_baskets'),
  restoreSavedBasket: (savedBasketId: string) =>
    invoke<BasketWithItems>('restore_saved_basket', { savedBasketId }),
  renameSavedBasket: (basketId: string, title: string) =>
    invoke<void>('rename_saved_basket', { basketId, title }),
  deleteSavedBasket: (basketId: string) =>
    invoke<void>('delete_saved_basket', { basketId }),
  listExecutionHistory: (limit = 100) =>
    invoke<ExecutionRecord[]>('list_execution_history', { limit }),
  getUsageSummary: () => invoke<UsageSummary>('get_usage_summary'),
  resetUsageStats: () => invoke<void>('reset_usage_stats'),

  // Templates
  listTemplates: () => invoke<Template[]>('list_templates'),
  upsertTemplate: (args: {
    id?: string | null;
    name: string;
    category: 'prompt' | 'structuring';
    content: string;
  }) => invoke<Template>('upsert_template', args),
  deleteTemplate: (id: string) => invoke<void>('delete_template', { id }),

  // Capture & Annotations
  triggerScreenCapture: () => invoke<void>('trigger_screen_capture'),
  getPendingCapture: () => invoke<PendingCaptureInfo | null>('get_pending_capture'),
  confirmRegionCapture: (region: CaptureRegion) =>
    invoke<void>('confirm_region_capture', { region }),
  cancelRegionCapture: () => invoke<void>('cancel_region_capture'),
  saveAnnotatedCapture: (args: {
    itemId: string;
    annotationsJson: string;
    flattenedPngBase64: string;
    caption?: string | null;
  }) => invoke<void>('save_annotated_capture', args),
  readImageDataUrl: (path: string) => invoke<string>('read_image_data_url', { path }),

  // Clipboard & Paste
  copyCompiledContext: () => invoke<string>('copy_compiled_context'),
  triggerSmartPaste: () => invoke<void>('trigger_smart_paste'),

  // Settings & Keyring
  getDefaultStructuringPrompt: () => invoke<string>('get_default_structuring_prompt'),
  getSettings: () => invoke<AppSettings>('get_settings'),
  saveSettings: (settings: AppSettings) => invoke<AppSettings>('save_settings', { settings }),
  listApiProviderStatuses: () => invoke<ApiProviderStatus[]>('list_api_provider_statuses'),
  setProviderApiKey: (providerId: string, apiKey: string) =>
    invoke<void>('set_provider_api_key', { providerId, apiKey }),
  deleteProviderApiKey: (providerId: string) =>
    invoke<void>('delete_provider_api_key', { providerId }),

  // AI Engines
  detectCliEngines: () => invoke<CliEngineStatus[]>('detect_cli_engines'),
  discoverCliModels: (engineId: string) =>
    invoke<string[]>('discover_cli_models', { engineId }),
  testCliEngine: (engineId: string) => invoke<EngineTestResult>('test_cli_engine', { engineId }),
  discoverApiModels: (providerId: string) =>
    invoke<string[]>('discover_api_models', { providerId }),
  testApiProvider: (providerId: string) =>
    invoke<EngineTestResult>('test_api_provider', { providerId }),
  structureActiveBasket: (requestId: string) =>
    invoke<string>('structure_active_basket', { requestId }),
  executeActiveBasket: (requestId: string) =>
    invoke<string>('execute_active_basket', { requestId }),
  cancelGeneration: (requestId: string) =>
    invoke<boolean>('cancel_generation', { requestId }),

  // Windows
  openMainWindow: () => invoke<void>('open_main_window'),
  hideOverlayWindow: () => invoke<void>('hide_overlay_window'),
  toggleOverlayWindow: () => invoke<void>('toggle_overlay_window'),
};
