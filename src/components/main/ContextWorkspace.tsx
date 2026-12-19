import React, { useEffect, useRef, useState } from 'react';
import { open as openFileDialog } from '@tauri-apps/plugin-dialog';
import {
  Camera,
  Check,
  ClipboardPaste,
  Copy,
  FileText,
  FolderOpen,
  GripVertical,
  Image as ImageIcon,
  ImageOff,
  MessageSquarePlus,
  PanelLeftOpen,
  Pencil,
  Plus,
  RotateCcw,
  Sparkles,
  Square,
  Trash2,
} from 'lucide-react';
import { getTranslator, type Language } from '../../i18n/translations';
import { compileBasket } from '../../lib/compiler';
import { api, isTauriRuntime, safeListen } from '../../lib/tauri';
import { checkEngineVisionSupport } from '../../lib/vision';
import type {
  AiStreamEvent,
  AppSettings,
  BasketItem,
  BasketWithItems,
  ItemType,
} from '../../types';
import { AnnotationEditor } from '../annotation/AnnotationEditor';
import { ScratLogoBadge } from '../icons/AcornIcon';

interface ContextWorkspaceProps {
  settings: AppSettings;
  language: Language;
  sidebarCollapsed: boolean;
  onExpandSidebar: () => void;
  onUpdateSettings: (next: AppSettings) => Promise<void>;
  onOpenSettings: () => void;
}

export const ContextWorkspace: React.FC<ContextWorkspaceProps> = ({
  settings,
  language,
  sidebarCollapsed,
  onExpandSidebar,
  onUpdateSettings,
  onOpenSettings,
}) => {
  const t = getTranslator(language);
  const [data, setData] = useState<BasketWithItems | null>(null);
  const [thumbs, setThumbs] = useState<Record<string, string>>({});
  const [annotating, setAnnotating] = useState<BasketItem | null>(null);
  const [dragId, setDragId] = useState<string | null>(null);

  const [menuOpen, setMenuOpen] = useState(false);
  const menuRef = useRef<HTMLDivElement>(null);

  const [showAddForm, setShowAddForm] = useState(false);
  const [newType, setNewType] = useState<ItemType>('note');
  const [newTitle, setNewTitle] = useState('');
  const [newContent, setNewContent] = useState('');
  const [newSourceTag, setNewSourceTag] = useState('');

  const [showPrompt, setShowPrompt] = useState(false);
  const [generating, setGenerating] = useState(false);
  const [activeRequestId, setActiveRequestId] = useState<string | null>(null);
  const [lastEngineLabel, setLastEngineLabel] = useState<string | null>(null);
  const [streamError, setStreamError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);

  const loadAll = async () => {
    if (!isTauriRuntime()) return;
    try {
      const b = await api.getActiveBasket();
      setData(b);
      if (b.basket.prompt.trim()) setShowPrompt(true);

      const nextThumbs: Record<string, string> = {};
      for (const item of b.items) {
        if (item.itemType === 'screenshot') {
          const p = item.annotatedImagePath || item.originalImagePath;
          if (p) {
            try {
              nextThumbs[item.id] = await api.readImageDataUrl(p);
            } catch {
              // ignore
            }
          }
        }
      }
      setThumbs(nextThumbs);
    } catch {
      // ignore
    }
  };

  useEffect(() => {
    loadAll();
    const unlisteners: Array<() => void> = [];
    safeListen('basket-updated', () => loadAll()).then((u) => unlisteners.push(u));
    safeListen<string>('open-annotation-editor', async (itemId) => {
      const b = await api.getActiveBasket();
      const found = b.items.find((i) => i.id === itemId);
      if (found) setAnnotating(found);
    }).then((u) => unlisteners.push(u));

    const handleOutside = (e: MouseEvent) => {
      if (menuRef.current && !menuRef.current.contains(e.target as Node)) {
        setMenuOpen(false);
      }
    };
    window.addEventListener('mousedown', handleOutside);
    return () => {
      unlisteners.forEach((u) => u());
      window.removeEventListener('mousedown', handleOutside);
    };
  }, []);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    safeListen<AiStreamEvent>('ai-stream-event', (ev) => {
      if (activeRequestId && ev.requestId !== activeRequestId) return;
      if (ev.engineLabel) setLastEngineLabel(ev.engineLabel);
      if (ev.error) {
        setStreamError(ev.error === 'cancelled' ? t('generationStopped') : ev.error);
      }
      if (ev.done) {
        setGenerating(false);
        setActiveRequestId(null);
        loadAll();
      }
    }).then((u) => {
      unlisten = u;
    });
    return () => {
      unlisten?.();
    };
  }, [activeRequestId]);

  const handleAddItem = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newContent.trim() && !newTitle.trim()) return;
    await api.addBasketItem({
      itemType: newType,
      title: newTitle.trim() || newContent.trim().split('\n')[0].slice(0, 40),
      content: newContent.trim(),
      sourceTag: newType === 'ai_analysis' ? newSourceTag.trim() || 'AI' : null,
    });
    setNewTitle('');
    setNewContent('');
    setNewSourceTag('');
    setShowAddForm(false);
    await loadAll();
  };

  const handlePickFile = async () => {
    setMenuOpen(false);
    try {
      const selected = await openFileDialog({ multiple: false });
      if (typeof selected === 'string' && selected) {
        const name = selected.split(/[/\\]/).pop() || selected;
        await api.addBasketItem({
          itemType: 'file',
          title: name,
          content: selected,
          filePath: selected,
        });
        await loadAll();
      }
    } catch {
      // ignore cancelled
    }
  };

  const handleScreenCapture = async () => {
    setMenuOpen(false);
    await api.triggerScreenCapture();
  };

  const activeEngine = settings.structuringEngine || settings.primaryEngine;
  const resolvedActiveModel = activeEngine
    ? activeEngine.engineType === 'cli'
      ? activeEngine.model ||
        settings.cliConfigs.find((c) => c.id === activeEngine.engineId)?.selectedModel ||
        ''
      : activeEngine.model ||
        settings.apiConfigs.find((a) => a.id === activeEngine.engineId)?.selectedModel ||
        settings.apiConfigs.find((a) => a.id === activeEngine.engineId)?.defaultModel ||
        ''
    : '';
  const hasModelSelected = Boolean(activeEngine && resolvedActiveModel.trim());

  const handleGenerate = async () => {
    if (!hasModelSelected) {
      setStreamError(t('noModelSelectedError'));
      return;
    }
    const reqId = crypto.randomUUID();
    setActiveRequestId(reqId);
    setStreamError(null);
    setGenerating(true);
    try {
      await api.structureActiveBasket(reqId);
    } catch (err) {
      setStreamError(String(err));
      setGenerating(false);
      setActiveRequestId(null);
    }
  };

  const handleStop = async () => {
    if (activeRequestId) {
      await api.cancelGeneration(activeRequestId).catch(() => {});
    }
    setGenerating(false);
    setActiveRequestId(null);
    setStreamError(t('generationStopped'));
  };

  const handleCopy = async () => {
    await api.copyCompiledContext();
    setCopied(true);
    setTimeout(() => setCopied(false), 1800);
  };

  const handleDropOn = async (targetId: string) => {
    if (!dragId || dragId === targetId || !data) return;
    const ids = data.items.map((i) => i.id);
    const from = ids.indexOf(dragId);
    const to = ids.indexOf(targetId);
    if (from < 0 || to < 0) return;
    ids.splice(from, 1);
    ids.splice(to, 0, dragId);
    setDragId(null);
    await api.reorderBasketItems(ids);
    await loadAll();
  };

  const basket = data?.basket;
  const items = data?.items ?? [];
  const hasGenerated = Boolean(basket?.structuredContent?.trim());
  const isGeneratedView = basket?.activeView === 'structured' && hasGenerated;
  const hasScreenshots = items.some((i) => i.itemType === 'screenshot');
  const visionStatus = checkEngineVisionSupport(settings, activeEngine, resolvedActiveModel);

  return (
    <div className="h-full flex flex-col relative overflow-hidden">
      {/* Top Header Bar */}
      <header
        className="h-14 px-6 border-b flex items-center justify-between gap-3 shrink-0"
        style={{ borderColor: 'var(--scrat-border)' }}
      >
        <div className="flex items-center gap-3 min-w-0">
          {sidebarCollapsed && (
            <button
              type="button"
              onClick={onExpandSidebar}
              className="p-2 rounded-lg border cursor-pointer hover:bg-black/5 dark:hover:bg-white/5"
              style={{ borderColor: 'var(--scrat-border)' }}
            >
              <PanelLeftOpen className="w-4 h-4" />
            </button>
          )}
          <div className="min-w-0">
            <h1 className="text-sm font-semibold truncate">
              {basket?.title || 'Contexte'}
            </h1>
          </div>

          {hasGenerated && (
            <div className="inline-flex rounded-lg p-0.5 border ml-2" style={{ borderColor: 'var(--scrat-border)' }}>
              <button
                type="button"
                onClick={() => api.updateActiveBasketMeta({ activeView: 'raw' })}
                className={`px-2.5 py-1 rounded-md text-[11px] font-medium cursor-pointer ${
                  !isGeneratedView ? 'scrat-primary-btn' : ''
                }`}
              >
                {t('rawView')} ({items.length})
              </button>
              <button
                type="button"
                onClick={() => api.updateActiveBasketMeta({ activeView: 'structured' })}
                className={`px-2.5 py-1 rounded-md text-[11px] font-medium cursor-pointer ${
                  isGeneratedView ? 'scrat-primary-btn' : ''
                }`}
              >
                {t('generatedView')}
              </button>
            </div>
          )}

          {items.length > 0 && !isGeneratedView && (
            <button
              type="button"
              onClick={() => api.clearActiveBasket().then(loadAll)}
              className="px-2 py-1 rounded-lg text-[11px] flex items-center gap-1 hover:text-red-500 cursor-pointer"
              style={{ color: 'var(--scrat-text-muted)' }}
            >
              <Trash2 className="w-3 h-3" />
              {t('clear')}
            </button>
          )}
        </div>

        {/* Top-Right Outlined Emerald Button: + Ajouter du contexte */}
        <div className="relative shrink-0" ref={menuRef}>
          <button
            type="button"
            onClick={() => setMenuOpen((o) => !o)}
            className="px-3.5 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 cursor-pointer transition border"
            style={{
              borderColor: 'rgba(var(--scrat-primary-rgb), 0.45)',
              backgroundColor: 'rgba(var(--scrat-primary-rgb), 0.10)',
              color: 'var(--scrat-primary)',
            }}
          >
            <Plus className="w-3.5 h-3.5" />
            <span>{t('addContext')}</span>
          </button>

          {menuOpen && (
            <div
              className="absolute right-0 mt-2 w-52 rounded-xl p-1.5 shadow-xl border z-30"
              style={{
                backgroundColor: 'var(--scrat-surface-solid)',
                borderColor: 'var(--scrat-border)',
              }}
            >
              <button
                type="button"
                onClick={handleScreenCapture}
                className="w-full px-3 py-2 rounded-lg text-xs font-medium flex items-center gap-2.5 hover:bg-black/5 dark:hover:bg-white/5 cursor-pointer text-left"
              >
                <Camera className="w-4 h-4" style={{ color: 'var(--scrat-primary)' }} />
                <span>{t('screenshot')}</span>
              </button>
              <button
                type="button"
                onClick={() => {
                  setMenuOpen(false);
                  setShowAddForm(true);
                }}
                className="w-full px-3 py-2 rounded-lg text-xs font-medium flex items-center gap-2.5 hover:bg-black/5 dark:hover:bg-white/5 cursor-pointer text-left"
              >
                <FileText className="w-4 h-4" style={{ color: 'var(--scrat-primary)' }} />
                <span>{t('noteOrCode')}</span>
              </button>
              <button
                type="button"
                onClick={handlePickFile}
                className="w-full px-3 py-2 rounded-lg text-xs font-medium flex items-center gap-2.5 hover:bg-black/5 dark:hover:bg-white/5 cursor-pointer text-left"
              >
                <FolderOpen className="w-4 h-4" style={{ color: 'var(--scrat-primary)' }} />
                <span>{t('importFile')}</span>
              </button>
            </div>
          )}
        </div>
      </header>

      {/* Center Editorial Scroll Column */}
      <div className="flex-1 overflow-y-auto px-6 py-6 pb-32">
        <div className="max-w-3xl mx-auto w-full space-y-4">
          {showAddForm && (
            <form onSubmit={handleAddItem} className="scrat-card rounded-xl p-4 space-y-2.5">
              <div className="flex flex-wrap items-center gap-2">
                <select
                  value={newType}
                  onChange={(e) => setNewType(e.target.value as ItemType)}
                  className="text-xs px-2.5 py-1.5 rounded-lg border"
                  style={{ borderColor: 'var(--scrat-border)' }}
                >
                  <option value="note">{t('typeNote')}</option>
                  <option value="code">{t('typeCode')}</option>
                  <option value="ai_analysis">{t('typeAi')}</option>
                </select>
                <input
                  type="text"
                  value={newTitle}
                  onChange={(e) => setNewTitle(e.target.value)}
                  placeholder={t('noteTitlePlaceholder')}
                  className="flex-1 min-w-[140px] text-xs px-2.5 py-1.5 rounded-lg border bg-transparent"
                  style={{ borderColor: 'var(--scrat-border)' }}
                />
                {newType === 'ai_analysis' && (
                  <input
                    type="text"
                    value={newSourceTag}
                    onChange={(e) => setNewSourceTag(e.target.value)}
                    placeholder={t('sourcePlaceholder')}
                    className="w-40 text-xs px-2.5 py-1.5 rounded-lg border bg-transparent"
                    style={{ borderColor: 'var(--scrat-border)' }}
                  />
                )}
              </div>
              <textarea
                rows={4}
                autoFocus
                value={newContent}
                onChange={(e) => setNewContent(e.target.value)}
                placeholder={t('noteContentPlaceholder')}
                className="w-full text-xs font-mono p-2.5 rounded-lg border bg-transparent resize-y"
                style={{ borderColor: 'var(--scrat-border)' }}
              />
              <div className="flex justify-end gap-2">
                <button
                  type="button"
                  onClick={() => setShowAddForm(false)}
                  className="px-3 py-1.5 rounded-lg text-xs border cursor-pointer"
                  style={{ borderColor: 'var(--scrat-border)' }}
                >
                  {t('cancel')}
                </button>
                <button
                  type="submit"
                  className="px-3.5 py-1.5 rounded-lg text-xs font-semibold scrat-primary-btn cursor-pointer"
                >
                  {t('add')}
                </button>
              </div>
            </form>
          )}

          {streamError && (
            <div className="scrat-card rounded-xl p-3 border-red-500/40 text-xs text-red-500 flex items-center justify-between gap-2">
              <span>{streamError}</span>
              {!hasModelSelected && (
                <button
                  type="button"
                  onClick={onOpenSettings}
                  className="px-2.5 py-1 rounded-lg scrat-primary-btn text-xs font-semibold cursor-pointer shrink-0"
                >
                  {t('chooseModel')}
                </button>
              )}
            </div>
          )}

          {hasScreenshots && hasModelSelected && !visionStatus.supported && (
            <div
              className="rounded-lg px-3.5 py-2 border text-xs flex items-center justify-between gap-3"
              style={{
                backgroundColor: 'var(--scrat-surface)',
                borderColor: 'var(--scrat-border)',
                color: 'var(--scrat-text-muted)',
              }}
            >
              <div className="flex items-center gap-2 min-w-0">
                <ImageOff className="w-3.5 h-3.5 shrink-0 opacity-75" />
                <span className="truncate">
                  {visionStatus.reason === 'cli_text_only'
                    ? t('visionWarningCli')
                    : t('visionWarningModel')}
                </span>
              </div>
              <span className="text-[11px] font-mono opacity-65 shrink-0">
                {resolvedActiveModel}
              </span>
            </div>
          )}

          {isGeneratedView ? (
            <div className="space-y-2.5">
              <div className="flex items-center justify-between gap-2">
                <div className="flex items-center gap-2">
                  <span className="text-[11px] font-semibold uppercase tracking-wider" style={{ color: 'var(--scrat-text-muted)' }}>
                    {t('generatedView')}
                  </span>
                  {lastEngineLabel && (
                    <span
                      className="text-[11px] px-2 py-0.5 rounded-md font-mono"
                      style={{
                        background: 'rgba(var(--scrat-primary-rgb), 0.12)',
                        color: 'var(--scrat-primary)',
                      }}
                    >
                      {t('generatedWith')} {lastEngineLabel}
                    </span>
                  )}
                </div>
                <button
                  type="button"
                  onClick={() => api.updateActiveBasketMeta({ activeView: 'raw' })}
                  className="text-xs flex items-center gap-1 hover:underline cursor-pointer"
                  style={{ color: 'var(--scrat-text-muted)' }}
                >
                  <RotateCcw className="w-3 h-3" />
                  {t('revertToRaw')}
                </button>
              </div>
              <textarea
                rows={18}
                value={basket?.structuredContent ?? ''}
                onChange={(e) =>
                  data &&
                  setData({
                    ...data,
                    basket: { ...data.basket, structuredContent: e.target.value },
                  })
                }
                onBlur={(e) => api.updateActiveBasketMeta({ structuredContent: e.target.value })}
                className="w-full rounded-xl p-4 text-xs font-mono scrat-card resize-y focus:outline-none leading-relaxed"
              />
            </div>
          ) : items.length === 0 ? (
            <div className="pt-16 flex items-center justify-center">
              <div className="scrat-card rounded-2xl p-8 text-center space-y-3 max-w-md">
                <ScratLogoBadge size="lg" className="mx-auto" />
                <p className="text-sm font-semibold">{t('emptyTitle')}</p>
                <p className="text-xs leading-relaxed" style={{ color: 'var(--scrat-text-muted)' }}>
                  {t('emptyHint')}
                </p>
                {!hasModelSelected && (
                  <button
                    type="button"
                    onClick={onOpenSettings}
                    className="px-3.5 py-1.5 rounded-lg text-xs font-medium border cursor-pointer hover:bg-black/5 dark:hover:bg-white/5"
                    style={{ borderColor: 'var(--scrat-border)' }}
                  >
                    {t('configureAiHint')} {t('configureAiBtn')}
                  </button>
                )}
              </div>
            </div>
          ) : (
            <div className="space-y-4">
              {items.map((item) => (
                <div
                  key={item.id}
                  draggable
                  onDragStart={() => setDragId(item.id)}
                  onDragOver={(e) => e.preventDefault()}
                  onDrop={() => handleDropOn(item.id)}
                  className="group scrat-card rounded-xl p-4 space-y-3"
                >
                  {/* Card Micro-Header */}
                  <div className="flex items-center justify-between gap-2">
                    <div className="flex items-center gap-2 min-w-0">
                      <GripVertical className="w-3.5 h-3.5 opacity-30 group-hover:opacity-70 cursor-grab shrink-0" />
                      <span
                        className="text-[11px] font-mono uppercase tracking-wider truncate"
                        style={{ color: 'var(--scrat-text-muted)' }}
                      >
                        {item.itemType === 'screenshot'
                          ? t('screenshot')
                          : item.itemType === 'code'
                            ? `CODE · ${item.title}`
                            : item.itemType === 'file'
                              ? `FILE · ${item.title}`
                              : item.itemType === 'ai_analysis'
                                ? `AI · ${item.sourceTag || 'External'}`
                                : `NOTE${item.title ? ` · ${item.title}` : ''}`}
                      </span>
                      {item.itemType === 'screenshot' && item.annotatedImagePath && (
                        <span
                          className="text-[10px] px-1.5 py-0.5 rounded font-medium"
                          style={{
                            background: 'rgba(var(--scrat-primary-rgb), 0.14)',
                            color: 'var(--scrat-primary)',
                          }}
                        >
                          {t('annotated')}
                        </span>
                      )}
                    </div>

                    <div className="flex items-center gap-1.5 shrink-0">
                      {item.itemType === 'screenshot' && (
                        <button
                          type="button"
                          onClick={() => setAnnotating(item)}
                          className="px-2.5 py-1 rounded-lg text-[11px] font-medium flex items-center gap-1.5 border cursor-pointer hover:bg-black/5 dark:hover:bg-white/5"
                          style={{ borderColor: 'var(--scrat-border)' }}
                        >
                          <Pencil className="w-3 h-3" />
                          {t('annotate')}
                        </button>
                      )}
                      <button
                        type="button"
                        onClick={() => api.deleteBasketItem(item.id).then(loadAll)}
                        className="opacity-50 group-hover:opacity-100 p-1 rounded-lg hover:text-red-500 cursor-pointer"
                        title={t('delete')}
                      >
                        <Trash2 className="w-3.5 h-3.5" />
                      </button>
                    </div>
                  </div>

                  {/* Card Body */}
                  {item.itemType === 'screenshot' ? (
                    <div className="space-y-2.5">
                      {thumbs[item.id] ? (
                        <img
                          src={thumbs[item.id]}
                          alt={item.title}
                          className="w-full max-h-72 object-contain rounded-lg border bg-black/20"
                          style={{ borderColor: 'var(--scrat-border)' }}
                        />
                      ) : (
                        <div className="w-full h-36 rounded-lg bg-black/15 flex items-center justify-center">
                          <ImageIcon className="w-6 h-6 opacity-40" />
                        </div>
                      )}
                      <input
                        type="text"
                        defaultValue={item.caption ?? ''}
                        onBlur={(e) =>
                          api.updateBasketItem({
                            itemId: item.id,
                            caption: e.target.value || null,
                          })
                        }
                        placeholder={t('captionPlaceholder')}
                        className="w-full text-xs bg-transparent border-b py-1 focus:outline-none"
                        style={{ borderColor: 'var(--scrat-border)' }}
                      />
                    </div>
                  ) : item.itemType === 'code' ? (
                    <pre className="text-xs font-mono whitespace-pre-wrap overflow-x-auto leading-relaxed">
                      {item.content}
                    </pre>
                  ) : item.itemType === 'file' ? (
                    <p className="text-xs font-mono truncate" style={{ color: 'var(--scrat-text-muted)' }}>
                      {item.filePath || item.content}
                    </p>
                  ) : (
                    <p className="text-[13px] whitespace-pre-wrap leading-relaxed">
                      {item.content}
                    </p>
                  )}
                </div>
              ))}
            </div>
          )}
        </div>
      </div>

      {/* Floating Bottom Command Dock */}
      <div className="absolute bottom-5 left-1/2 -translate-x-1/2 w-[calc(100%-3rem)] max-w-3xl z-20">
        <div className="scrat-dock rounded-xl p-2 space-y-2">
          {showPrompt && (
            <textarea
              rows={2}
              value={basket?.prompt ?? ''}
              onChange={(e) =>
                data && setData({ ...data, basket: { ...data.basket, prompt: e.target.value } })
              }
              onBlur={(e) => api.updateActiveBasketMeta({ prompt: e.target.value })}
              placeholder={t('promptPlaceholder')}
              className="w-full text-xs p-2.5 rounded-lg border bg-transparent resize-none focus:outline-none"
              style={{ borderColor: 'var(--scrat-border)' }}
            />
          )}

          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-1.5">
              <button
                type="button"
                onClick={() => setShowPrompt((p) => !p)}
                className={`px-2.5 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 cursor-pointer transition hover:bg-black/5 dark:hover:bg-white/5 ${
                  showPrompt ? 'ring-1 ring-[var(--scrat-primary)]' : ''
                }`}
              >
                <MessageSquarePlus className="w-3.5 h-3.5" />
                <span>+ {t('addPrompt')}</span>
              </button>

              <button
                type="button"
                disabled={items.length === 0 && !basket?.prompt.trim()}
                onClick={handleCopy}
                className="px-2.5 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 cursor-pointer disabled:opacity-40 hover:bg-black/5 dark:hover:bg-white/5"
              >
                {copied ? <Check className="w-3.5 h-3.5" /> : <Copy className="w-3.5 h-3.5" />}
                <span>{copied ? t('copied') : t('copy')}</span>
              </button>

              <button
                type="button"
                disabled={items.length === 0 && !basket?.prompt.trim()}
                onClick={() => api.triggerSmartPaste()}
                className="px-2.5 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 cursor-pointer disabled:opacity-40 hover:bg-black/5 dark:hover:bg-white/5"
              >
                <ClipboardPaste className="w-3.5 h-3.5" />
                <span>{t('paste')}</span>
              </button>

              {hasScreenshots && (
                <label className="hidden sm:flex items-center gap-1.5 text-[11px] cursor-pointer select-none ml-1.5" style={{ color: 'var(--scrat-text-muted)' }}>
                  <input
                    type="checkbox"
                    checked={settings.includeScreenshots}
                    onChange={(e) =>
                      onUpdateSettings({
                        ...settings,
                        includeScreenshots: e.target.checked,
                      })
                    }
                    className="accent-[var(--scrat-primary)] cursor-pointer"
                  />
                  <span>{t('includeScreenshots')}</span>
                </label>
              )}
            </div>

            <div>
              {generating ? (
                <button
                  type="button"
                  onClick={handleStop}
                  className="px-4 py-1.5 rounded-lg text-xs font-semibold flex items-center gap-1.5 bg-red-600 hover:bg-red-700 text-white cursor-pointer"
                >
                  <Square className="w-3.5 h-3.5 fill-current" />
                  {t('stopGeneration')}
                </button>
              ) : (
                <button
                  type="button"
                  disabled={items.length === 0 && !basket?.prompt.trim()}
                  onClick={handleGenerate}
                  className="px-4 py-1.5 rounded-lg text-xs font-semibold flex items-center gap-1.5 scrat-primary-btn cursor-pointer disabled:opacity-40"
                >
                  <Sparkles className="w-3.5 h-3.5" />
                  {t('generateContext')}
                </button>
              )}
            </div>
          </div>
        </div>
      </div>

      {annotating && (
        <AnnotationEditor
          item={annotating}
          language={language}
          onClose={() => setAnnotating(null)}
          onSaved={loadAll}
        />
      )}
      <span className="hidden">{compileBasket.name}</span>
    </div>
  );
};
