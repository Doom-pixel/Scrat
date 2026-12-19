import React, { useEffect, useRef, useState } from 'react';
import {
  Check,
  ImageOff,
  Moon,
  PanelLeftClose,
  Pencil,
  Plus,
  RefreshCw,
  Settings,
  Sun,
  Trash2,
} from 'lucide-react';
import { APP_NAME } from '../../constants/app';
import { getTranslator, type Language } from '../../i18n/translations';
import { formatUsd } from '../../lib/cost';
import { api, isTauriRuntime } from '../../lib/tauri';
import { checkEngineVisionSupport, isModelNameTextOnly } from '../../lib/vision';
import type { AppSettings, BasketWithItems, UsageSummary } from '../../types';
import { ScratLogoBadge } from '../icons/AcornIcon';

interface SidebarProps {
  collapsed: boolean;
  onToggleCollapse: () => void;
  language: Language;
  settings: AppSettings;
  history: BasketWithItems[];
  usage: UsageSummary | null;
  isDark: boolean;
  inSettings: boolean;
  onNewChat: () => void;
  onRestoreHistory: (id: string) => void;
  onRenameHistory: (id: string, title: string) => void;
  onDeleteHistory: (id: string) => void;
  onToggleDark: () => void;
  onOpenSettings: () => void;
  onUpdateSettings: (next: AppSettings) => Promise<void>;
}

export const Sidebar: React.FC<SidebarProps> = ({
  collapsed,
  onToggleCollapse,
  language,
  settings,
  history,
  usage,
  isDark,
  inSettings,
  onNewChat,
  onRestoreHistory,
  onRenameHistory,
  onDeleteHistory,
  onToggleDark,
  onOpenSettings,
  onUpdateSettings,
}) => {
  const [editingId, setEditingId] = useState<string | null>(null);
  const [editingTitle, setEditingTitle] = useState('');
  const [pickerOpen, setPickerOpen] = useState(false);
  const [models, setModels] = useState<string[]>([]);
  const [loadingModels, setLoadingModels] = useState(false);
  const [modelsError, setModelsError] = useState<string | null>(null);
  const [search, setSearch] = useState('');
  const [customModel, setCustomModel] = useState('');
  const pickerRef = useRef<HTMLDivElement>(null);

  const activeEngine = settings.structuringEngine || settings.primaryEngine;

  const activeSourceName = activeEngine
    ? activeEngine.engineType === 'cli'
      ? settings.cliConfigs.find((c) => c.id === activeEngine.engineId)?.name || activeEngine.engineId
      : settings.apiConfigs.find((a) => a.id === activeEngine.engineId)?.name || activeEngine.engineId
    : null;

  const activeModelName = activeEngine
    ? activeEngine.engineType === 'cli'
      ? activeEngine.model ||
        settings.cliConfigs.find((c) => c.id === activeEngine.engineId)?.selectedModel ||
        ''
      : activeEngine.model ||
        settings.apiConfigs.find((a) => a.id === activeEngine.engineId)?.selectedModel ||
        settings.apiConfigs.find((a) => a.id === activeEngine.engineId)?.defaultModel ||
        ''
    : '';

  const loadAvailableModels = async () => {
    if (!activeEngine || !isTauriRuntime()) return;
    setLoadingModels(true);
    setModelsError(null);
    try {
      const list =
        activeEngine.engineType === 'cli'
          ? await api.discoverCliModels(activeEngine.engineId)
          : await api.discoverApiModels(activeEngine.engineId);
      setModels(list);
    } catch (err) {
      setModels([]);
      setModelsError(String(err));
    } finally {
      setLoadingModels(false);
    }
  };

  useEffect(() => {
    if (pickerOpen) {
      setCustomModel(activeModelName);
      loadAvailableModels();
    }
  }, [pickerOpen, activeEngine?.engineId, activeEngine?.engineType]);

  useEffect(() => {
    const onOutside = (e: MouseEvent) => {
      if (pickerRef.current && !pickerRef.current.contains(e.target as Node)) {
        setPickerOpen(false);
      }
    };
    window.addEventListener('mousedown', onOutside);
    return () => window.removeEventListener('mousedown', onOutside);
  }, []);

  if (collapsed) return null;

  const t = getTranslator(language);
  const monthTokens = usage?.monthTokens ?? 0;
  const monthRequests = usage?.monthRequests ?? 0;
  const quota = usage?.monthlyQuota ?? 0;

  const handleSelectModel = async (modelId: string) => {
    if (!activeEngine) return;
    const trimmed = modelId.trim();
    const nextRef = { ...activeEngine, model: trimmed };
    const nextCliConfigs =
      activeEngine.engineType === 'cli'
        ? settings.cliConfigs.map((c) =>
            c.id === activeEngine.engineId ? { ...c, selectedModel: trimmed } : c
          )
        : settings.cliConfigs;
    const nextApiConfigs =
      activeEngine.engineType === 'api'
        ? settings.apiConfigs.map((a) =>
            a.id === activeEngine.engineId ? { ...a, selectedModel: trimmed } : a
          )
        : settings.apiConfigs;

    await onUpdateSettings({
      ...settings,
      cliConfigs: nextCliConfigs,
      apiConfigs: nextApiConfigs,
      primaryEngine: nextRef,
      structuringEngine: nextRef,
    });
    setPickerOpen(false);
  };

  const filteredModels = models.filter((m) =>
    m.toLowerCase().includes(search.trim().toLowerCase())
  );
  const activeVision = checkEngineVisionSupport(settings, activeEngine, activeModelName);
  const activeApiProv =
    activeEngine?.engineType === 'api'
      ? settings.apiConfigs.find((a) => a.id === activeEngine.engineId)
      : undefined;

  return (
    <aside
      className="w-60 shrink-0 h-full flex flex-col justify-between border-r px-3 py-3 select-none relative"
      style={{
        borderColor: 'var(--scrat-border)',
        backgroundColor: 'var(--scrat-sidebar-bg)',
      }}
    >
      {/* Top: Brand + Collapse + New Chat + Sessions */}
      <div className="flex flex-col min-h-0 flex-1 gap-3.5">
        <div className="flex items-center justify-between px-1">
          <div className="flex items-center gap-2.5">
            <ScratLogoBadge size="md" />
            <span className="text-[15px] font-semibold tracking-tight">{APP_NAME}</span>
          </div>
          <button
            type="button"
            onClick={onToggleCollapse}
            className="p-1.5 rounded-lg hover:bg-black/5 dark:hover:bg-white/5 cursor-pointer"
            style={{ color: 'var(--scrat-text-muted)' }}
          >
            <PanelLeftClose className="w-4 h-4" strokeWidth={1.75} />
          </button>
        </div>

        <button
          type="button"
          onClick={onNewChat}
          className="w-full py-2 px-3 rounded-lg text-xs font-medium flex items-center justify-center gap-2 border cursor-pointer hover:bg-black/5 dark:hover:bg-white/5 transition"
          style={{
            borderColor: 'var(--scrat-border)',
            backgroundColor: 'var(--scrat-surface)',
          }}
        >
          <Plus className="w-3.5 h-3.5" />
          <span>{t('newChat')}</span>
        </button>

        {/* History list */}
        <div className="flex-1 min-h-0 flex flex-col gap-1.5 pt-1">
          <p
            className="px-2 text-[10px] font-semibold uppercase tracking-widest"
            style={{ color: 'var(--scrat-text-muted)' }}
          >
            {t('history')}
          </p>
          <div className="flex-1 overflow-y-auto space-y-0.5 pr-0.5">
            {history.length === 0 ? (
              <p className="px-2 py-2 text-xs" style={{ color: 'var(--scrat-text-muted)' }}>
                {t('noHistory')}
              </p>
            ) : (
              history.map((entry) => {
                const isEditing = editingId === entry.basket.id;
                const commitRename = () => {
                  const trimmed = editingTitle.trim();
                  if (trimmed && trimmed !== entry.basket.title) {
                    onRenameHistory(entry.basket.id, trimmed);
                  }
                  setEditingId(null);
                };
                return (
                  <div
                    key={entry.basket.id}
                    className="group flex items-center gap-1 rounded-lg hover:bg-black/5 dark:hover:bg-white/5 pr-1"
                  >
                    {isEditing ? (
                      <input
                        type="text"
                        autoFocus
                        value={editingTitle}
                        onChange={(e) => setEditingTitle(e.target.value)}
                        onBlur={commitRename}
                        onKeyDown={(e) => {
                          if (e.key === 'Enter') {
                            e.preventDefault();
                            commitRename();
                          } else if (e.key === 'Escape') {
                            e.preventDefault();
                            setEditingId(null);
                          }
                        }}
                        className="flex-1 min-w-0 mx-1.5 my-1 px-2 py-0.5 rounded text-xs border bg-transparent focus:outline-none"
                        style={{ borderColor: 'var(--scrat-primary)' }}
                      />
                    ) : (
                      <>
                        <button
                          type="button"
                          onClick={() => onRestoreHistory(entry.basket.id)}
                          onDoubleClick={() => {
                            setEditingId(entry.basket.id);
                            setEditingTitle(entry.basket.title);
                          }}
                          className="flex-1 min-w-0 px-2.5 py-1.5 text-left flex items-center justify-between gap-2 cursor-pointer"
                        >
                          <span className="text-xs truncate">{entry.basket.title}</span>
                          {entry.items.length > 0 && (
                            <span
                              className="text-[10px] shrink-0 font-mono"
                              style={{ color: 'var(--scrat-text-muted)' }}
                            >
                              {entry.items.length}
                            </span>
                          )}
                        </button>
                        <button
                          type="button"
                          onClick={() => {
                            setEditingId(entry.basket.id);
                            setEditingTitle(entry.basket.title);
                          }}
                          className="opacity-0 group-hover:opacity-80 hover:!opacity-100 p-1 rounded cursor-pointer shrink-0"
                          title={t('rename')}
                        >
                          <Pencil className="w-3 h-3" />
                        </button>
                        <button
                          type="button"
                          onClick={() => onDeleteHistory(entry.basket.id)}
                          className="opacity-0 group-hover:opacity-80 hover:!opacity-100 p-1 rounded hover:text-red-500 cursor-pointer shrink-0"
                          title={t('delete')}
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                        </button>
                      </>
                    )}
                  </div>
                );
              })
            )}
          </div>
        </div>
      </div>

      {/* Compact Bottom Footer: Model & Usage left + Theme & Settings Gear right */}
      <div className="pt-3 border-t relative" style={{ borderColor: 'var(--scrat-border)' }} ref={pickerRef}>
        {pickerOpen && activeEngine && (
          <div
            className="absolute left-0 right-0 bottom-full mb-2 rounded-xl border shadow-2xl p-3 space-y-2.5 z-40"
            style={{
              backgroundColor: 'var(--scrat-surface-solid)',
              borderColor: 'var(--scrat-border)',
            }}
          >
            <div className="flex items-center justify-between gap-2">
              <span className="text-xs font-semibold truncate">{activeSourceName}</span>
              <div className="flex items-center gap-1.5">
                {!activeVision.supported && (
                  <span
                    className="inline-flex items-center gap-1 text-[10px] px-1.5 py-0.5 rounded bg-black/5 dark:bg-white/[0.06] font-medium"
                    style={{ color: 'var(--scrat-text-muted)' }}
                  >
                    <ImageOff className="w-3 h-3" />
                    {t('noImagesBadge')}
                  </span>
                )}
                <button
                  type="button"
                  onClick={loadAvailableModels}
                  className="p-1 rounded-lg hover:bg-black/5 dark:hover:bg-white/5 cursor-pointer"
                  title={t('discoverModels')}
                >
                  <RefreshCw className={`w-3.5 h-3.5 ${loadingModels ? 'animate-spin' : ''}`} />
                </button>
              </div>
            </div>

            <input
              type="text"
              value={search}
              onChange={(e) => setSearch(e.target.value)}
              placeholder={t('searchModelPlaceholder')}
              className="w-full px-2.5 py-1.5 rounded-lg text-xs border bg-transparent"
              style={{ borderColor: 'var(--scrat-border)' }}
            />

            <div className="max-h-44 overflow-y-auto space-y-1 pr-0.5">
              {loadingModels ? (
                <p className="text-xs py-2 text-center" style={{ color: 'var(--scrat-text-muted)' }}>
                  {t('loadingModels')}
                </p>
              ) : modelsError ? (
                <p className="text-[11px] py-2 px-1 text-red-500 break-words">
                  {modelsError}
                </p>
              ) : filteredModels.length === 0 ? (
                <p className="text-xs py-2 text-center" style={{ color: 'var(--scrat-text-muted)' }}>
                  {t('noModelsFound')}
                </p>
              ) : (
                filteredModels.map((m) => {
                  const selected = m === activeModelName;
                  const noImages =
                    activeEngine.engineType === 'cli' ||
                    (activeApiProv && !activeApiProv.supportsVision) ||
                    isModelNameTextOnly(m);
                  return (
                    <button
                      key={m}
                      type="button"
                      onClick={() => handleSelectModel(m)}
                      className="w-full px-2 py-1.5 rounded-lg text-xs font-mono flex items-center justify-between gap-2 hover:bg-black/5 dark:hover:bg-white/5 cursor-pointer text-left"
                      style={selected ? { color: 'var(--scrat-primary)' } : undefined}
                    >
                      <span className="truncate">{m}</span>
                      <span className="flex items-center gap-1 shrink-0">
                        {noImages && (
                          <span
                            title={t('noImagesBadge')}
                            style={{ color: 'var(--scrat-text-muted)' }}
                            className="opacity-65"
                          >
                            <ImageOff className="w-3 h-3" />
                          </span>
                        )}
                        {selected && <Check className="w-3.5 h-3.5" />}
                      </span>
                    </button>
                  );
                })
              )}
            </div>

            <div className="flex items-center gap-1 pt-1 border-t" style={{ borderColor: 'var(--scrat-border)' }}>
              <input
                type="text"
                value={customModel}
                onChange={(e) => setCustomModel(e.target.value)}
                onKeyDown={(e) => e.key === 'Enter' && handleSelectModel(customModel)}
                placeholder={t('modelPlaceholder')}
                className="flex-1 min-w-0 px-2 py-1 rounded-lg text-xs font-mono border bg-transparent"
                style={{ borderColor: 'var(--scrat-border)' }}
              />
              <button
                type="button"
                onClick={() => handleSelectModel(customModel)}
                className="px-2.5 py-1 rounded-lg text-[11px] font-semibold scrat-primary-btn cursor-pointer"
              >
                {t('applyModel')}
              </button>
            </div>

            <button
              type="button"
              onClick={() => {
                setPickerOpen(false);
                onOpenSettings();
              }}
              className="w-full text-[11px] text-center hover:underline cursor-pointer"
              style={{ color: 'var(--scrat-text-muted)' }}
            >
              {t('manageEngines')}
            </button>
          </div>
        )}

        <div className="flex items-center justify-between gap-2">
          <button
            type="button"
            onClick={() => (activeEngine ? setPickerOpen((o) => !o) : onOpenSettings())}
            className="min-w-0 flex-1 text-left px-1.5 py-1 rounded-lg hover:bg-black/5 dark:hover:bg-white/5 cursor-pointer"
          >
            <p className="text-xs font-semibold truncate">
              {activeEngine ? activeModelName || t('defaultCliModel') : t('noModel')}
            </p>
            <p className="text-[11px] truncate font-mono" style={{ color: 'var(--scrat-text-muted)' }}>
              {formatUsd(usage?.totalCostUsd ?? 0)} · {monthTokens.toLocaleString()} {t('tokens')}
              {quota > 0 ? ` / ${quota.toLocaleString()}` : ''} · {monthRequests} {t('requests')}
            </p>
          </button>

          <div className="flex items-center gap-1 shrink-0">
            <button
              type="button"
              onClick={onToggleDark}
              title={isDark ? t('darkMode') : t('lightMode')}
              className="w-8 h-8 rounded-lg border flex items-center justify-center cursor-pointer hover:bg-black/5 dark:hover:bg-white/5"
              style={{ borderColor: 'var(--scrat-border)' }}
            >
              {isDark ? <Moon className="w-3.5 h-3.5" /> : <Sun className="w-3.5 h-3.5" />}
            </button>
            <button
              type="button"
              onClick={onOpenSettings}
              title={t('settings')}
              className="w-8 h-8 rounded-lg border flex items-center justify-center cursor-pointer hover:bg-black/5 dark:hover:bg-white/5"
              style={
                inSettings
                  ? {
                      backgroundColor: 'var(--scrat-primary)',
                      borderColor: 'var(--scrat-primary)',
                      color: 'var(--scrat-primary-fg)',
                    }
                  : { borderColor: 'var(--scrat-border)' }
              }
            >
              <Settings className="w-3.5 h-3.5" strokeWidth={1.75} />
            </button>
          </div>
        </div>
      </div>
    </aside>
  );
};
