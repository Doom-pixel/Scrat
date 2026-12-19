import React, { useEffect, useState } from 'react';
import {
  Camera,
  Check,
  ClipboardPaste,
  Code2,
  Copy,
  FileText,
  GripVertical,
  Image as ImageIcon,
  ImageOff,
  Maximize2,
  MessageSquarePlus,
  PenTool,
  Plus,
  Sparkles,
  Square,
  Trash2,
  X,
} from 'lucide-react';
import { APP_NAME } from '../../constants/app';
import { getTranslator } from '../../i18n/translations';
import { api, safeListen } from '../../lib/tauri';
import { checkEngineVisionSupport } from '../../lib/vision';
import type { AiStreamEvent, AppSettings, BasketItem, BasketWithItems } from '../../types';
import { AnnotationEditor } from '../annotation/AnnotationEditor';
import { ScratLogoBadge } from '../icons/AcornIcon';

interface QuickOverlayProps {
  settings: AppSettings;
  onUpdateSettings: (next: AppSettings) => Promise<void>;
}

export const QuickOverlay: React.FC<QuickOverlayProps> = ({
  settings,
  onUpdateSettings,
}) => {
  const t = getTranslator(settings.language);
  const [data, setData] = useState<BasketWithItems | null>(null);
  const [thumbs, setThumbs] = useState<Record<string, string>>({});
  const [annotating, setAnnotating] = useState<BasketItem | null>(null);
  const [dragId, setDragId] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const [generating, setGenerating] = useState(false);
  const [activeRequestId, setActiveRequestId] = useState<string | null>(null);
  const [streamError, setStreamError] = useState<string | null>(null);
  const [addingNote, setAddingNote] = useState(false);
  const [noteText, setNoteText] = useState('');
  const [showPrompt, setShowPrompt] = useState(false);

  const loadAll = async () => {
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
    safeListen('overlay-opened', () => loadAll()).then((u) => unlisteners.push(u));
    safeListen<AiStreamEvent>('ai-stream-event', (ev) => {
      if (ev.error) {
        setStreamError(ev.error === 'cancelled' ? t('generationStopped') : ev.error);
      }
      if (ev.done) {
        setGenerating(false);
        setActiveRequestId(null);
        loadAll();
      }
    }).then((u) => unlisteners.push(u));

    const onKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && !annotating) {
        api.hideOverlayWindow().catch(() => {});
      }
    };
    window.addEventListener('keydown', onKey);
    return () => {
      unlisteners.forEach((u) => u());
      window.removeEventListener('keydown', onKey);
    };
  }, []);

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

  const handleAddQuickNote = async () => {
    if (!noteText.trim()) return;
    await api.addBasketItem({
      itemType: 'note',
      title: noteText.trim().split('\n')[0].slice(0, 40),
      content: noteText.trim(),
    });
    setNoteText('');
    setAddingNote(false);
    await loadAll();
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
  const hasScreenshots = items.some((i) => i.itemType === 'screenshot');
  const visionStatus = checkEngineVisionSupport(settings, activeEngine, resolvedActiveModel);

  return (
    <div
      className="h-screen w-screen scrat-gradient-bg flex flex-col overflow-hidden rounded-2xl border"
      style={{ borderColor: 'var(--scrat-border)' }}
    >
      <header
        data-tauri-drag-region
        className="px-4 py-2.5 flex items-center justify-between border-b shrink-0"
        style={{ borderColor: 'var(--scrat-border)' }}
      >
        <div className="flex items-center gap-2 pointer-events-none">
          <ScratLogoBadge size="sm" />
          <span className="font-semibold text-sm tracking-tight">{APP_NAME}</span>
        </div>
        <div className="flex items-center gap-1.5">
          <button
            type="button"
            onClick={() => api.openMainWindow()}
            className="p-1.5 rounded-lg hover:bg-black/5 dark:hover:bg-white/10 cursor-pointer"
          >
            <Maximize2 className="w-4 h-4" strokeWidth={1.75} />
          </button>
          <button
            type="button"
            onClick={() => api.hideOverlayWindow()}
            className="p-1.5 rounded-lg hover:bg-black/5 dark:hover:bg-white/10 cursor-pointer"
          >
            <X className="w-4 h-4" strokeWidth={1.75} />
          </button>
        </div>
      </header>

      <div className="flex-1 overflow-y-auto px-4 py-3 space-y-2.5">
        <div className="flex items-center justify-between gap-2">
          <div>
            {hasGenerated && (
              <div className="inline-flex rounded-lg p-0.5 border" style={{ borderColor: 'var(--scrat-border)' }}>
                <button
                  type="button"
                  onClick={() => api.updateActiveBasketMeta({ activeView: 'raw' })}
                  className={`px-2.5 py-1 rounded-md text-xs font-medium cursor-pointer ${
                    basket?.activeView === 'raw' ? 'text-white' : ''
                  }`}
                  style={basket?.activeView === 'raw' ? { background: 'var(--scrat-primary)' } : undefined}
                >
                  {t('rawView')}
                </button>
                <button
                  type="button"
                  onClick={() => api.updateActiveBasketMeta({ activeView: 'structured' })}
                  className={`px-2.5 py-1 rounded-md text-xs font-medium cursor-pointer ${
                    basket?.activeView === 'structured' ? 'text-white' : ''
                  }`}
                  style={
                    basket?.activeView === 'structured'
                      ? { background: 'var(--scrat-primary)' }
                      : undefined
                  }
                >
                  {t('generatedView')}
                </button>
              </div>
            )}
          </div>
          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => setAddingNote((v) => !v)}
              className="px-2 py-1 rounded-lg text-xs font-medium flex items-center gap-1 border cursor-pointer"
              style={{ borderColor: 'var(--scrat-border)' }}
            >
              <Plus className="w-3.5 h-3.5" />
              {t('typeNote')}
            </button>
            <button
              type="button"
              onClick={() => api.triggerScreenCapture()}
              className="px-2 py-1 rounded-lg text-xs font-medium flex items-center gap-1 border cursor-pointer"
              style={{ borderColor: 'var(--scrat-border)' }}
            >
              <Camera className="w-3.5 h-3.5" />
              {t('screenshot')}
            </button>
            {items.length > 0 && (
              <button
                type="button"
                onClick={() => api.clearActiveBasket().then(loadAll)}
                className="px-2 py-1 rounded-lg text-xs font-medium flex items-center gap-1 border cursor-pointer hover:text-red-500"
                style={{ borderColor: 'var(--scrat-border)' }}
              >
                <Trash2 className="w-3.5 h-3.5" />
                {t('clear')}
              </button>
            )}
          </div>
        </div>

        {addingNote && (
          <div className="scrat-card rounded-xl p-2.5 space-y-2">
            <textarea
              rows={2}
              autoFocus
              value={noteText}
              onChange={(e) => setNoteText(e.target.value)}
              placeholder={t('noteContentPlaceholder')}
              className="w-full text-xs bg-transparent resize-none focus:outline-none"
            />
            <div className="flex justify-end gap-1.5">
              <button
                type="button"
                onClick={() => setAddingNote(false)}
                className="px-2 py-1 text-xs rounded-md border cursor-pointer"
                style={{ borderColor: 'var(--scrat-border)' }}
              >
                {t('cancel')}
              </button>
              <button
                type="button"
                onClick={handleAddQuickNote}
                className="px-2.5 py-1 text-xs rounded-md scrat-primary-btn cursor-pointer"
              >
                {t('add')}
              </button>
            </div>
          </div>
        )}

        {streamError && (
          <div className="scrat-card rounded-xl p-3 border-red-500/40 text-xs text-red-500">
            {streamError}
          </div>
        )}

        {hasScreenshots && hasModelSelected && !visionStatus.supported && (
          <div
            className="rounded-lg px-3 py-2 border text-xs flex items-center gap-2"
            style={{
              backgroundColor: 'var(--scrat-surface)',
              borderColor: 'var(--scrat-border)',
              color: 'var(--scrat-text-muted)',
            }}
          >
            <ImageOff className="w-3.5 h-3.5 shrink-0 opacity-75" />
            <span>
              {visionStatus.reason === 'cli_text_only'
                ? t('visionWarningCli')
                : t('visionWarningModel')}
            </span>
          </div>
        )}

        {basket?.activeView === 'structured' && hasGenerated ? (
          <textarea
            rows={12}
            value={basket?.structuredContent ?? ''}
            onChange={(e) =>
              data &&
              setData({
                ...data,
                basket: { ...data.basket, structuredContent: e.target.value },
              })
            }
            onBlur={(e) => api.updateActiveBasketMeta({ structuredContent: e.target.value })}
            className="w-full rounded-xl p-3 text-xs font-mono scrat-card resize-y focus:outline-none"
          />
        ) : items.length === 0 ? (
          <div className="scrat-card rounded-xl p-6 text-center space-y-1.5">
            <p className="text-sm font-medium">{t('emptyTitle')}</p>
            <p className="text-xs" style={{ color: 'var(--scrat-text-muted)' }}>
              {t('emptyHint')}
            </p>
          </div>
        ) : (
          <div className="space-y-2">
            {items.map((item) => (
              <div
                key={item.id}
                draggable
                onDragStart={() => setDragId(item.id)}
                onDragOver={(e) => e.preventDefault()}
                onDrop={() => handleDropOn(item.id)}
                className="scrat-card rounded-xl p-2.5 flex items-start gap-2.5"
              >
                <GripVertical className="w-4 h-4 mt-0.5 shrink-0 opacity-40 cursor-grab" />
                {item.itemType === 'screenshot' ? (
                  <div className="flex-1 min-w-0 flex items-center gap-3">
                    {thumbs[item.id] ? (
                      <img
                        src={thumbs[item.id]}
                        alt={item.title}
                        className="w-16 h-12 object-cover rounded-lg border shrink-0"
                        style={{ borderColor: 'var(--scrat-border)' }}
                      />
                    ) : (
                      <div className="w-16 h-12 rounded-lg bg-black/10 flex items-center justify-center shrink-0">
                        <ImageIcon className="w-4 h-4 opacity-50" />
                      </div>
                    )}
                    <div className="flex-1 min-w-0 space-y-1">
                      <span className="text-xs font-semibold truncate block">{item.title}</span>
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
                        className="w-full text-xs bg-transparent border-b focus:outline-none py-0.5"
                        style={{ borderColor: 'var(--scrat-border)' }}
                      />
                    </div>
                    <button
                      type="button"
                      onClick={() => setAnnotating(item)}
                      className="px-2 py-1 rounded-lg text-xs font-medium flex items-center gap-1 border cursor-pointer shrink-0"
                      style={{ borderColor: 'var(--scrat-border)' }}
                    >
                      <PenTool className="w-3 h-3" />
                      {t('annotate')}
                    </button>
                  </div>
                ) : (
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-2">
                      {item.itemType === 'code' ? (
                        <Code2 className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--scrat-primary)' }} />
                      ) : (
                        <FileText className="w-3.5 h-3.5 shrink-0" style={{ color: 'var(--scrat-primary)' }} />
                      )}
                      <span className="text-xs font-semibold truncate">{item.title}</span>
                    </div>
                    <p className="text-xs mt-1 line-clamp-2" style={{ color: 'var(--scrat-text-muted)' }}>
                      {item.content || item.filePath}
                    </p>
                  </div>
                )}
                <button
                  type="button"
                  onClick={() => api.deleteBasketItem(item.id).then(loadAll)}
                  className="p-1 rounded hover:text-red-500 cursor-pointer shrink-0"
                >
                  <Trash2 className="w-3.5 h-3.5" />
                </button>
              </div>
            ))}
          </div>
        )}
      </div>

      <footer
        className="px-4 py-2.5 border-t space-y-2 shrink-0"
        style={{ borderColor: 'var(--scrat-border)' }}
      >
        {showPrompt && (
          <textarea
            rows={2}
            value={basket?.prompt ?? ''}
            onChange={(e) =>
              data && setData({ ...data, basket: { ...data.basket, prompt: e.target.value } })
            }
            onBlur={(e) => api.updateActiveBasketMeta({ prompt: e.target.value })}
            placeholder={t('promptPlaceholder')}
            className="w-full text-xs p-2 rounded-xl border bg-transparent resize-none focus:outline-none"
            style={{ borderColor: 'var(--scrat-border)' }}
          />
        )}

        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex items-center gap-1.5">
            {generating ? (
              <button
                type="button"
                onClick={handleStop}
                className="px-3 py-1.5 rounded-lg text-xs font-semibold flex items-center gap-1.5 bg-red-600 hover:bg-red-700 text-white cursor-pointer"
              >
                <Square className="w-3.5 h-3.5 fill-current" />
                {t('stopGeneration')}
              </button>
            ) : (
              <button
                type="button"
                disabled={items.length === 0 && !basket?.prompt.trim()}
                onClick={handleGenerate}
                className="px-3 py-1.5 rounded-lg text-xs font-semibold flex items-center gap-1.5 scrat-accent-gradient cursor-pointer disabled:opacity-45"
              >
                <Sparkles className="w-3.5 h-3.5" />
                {t('generateContext')}
              </button>
            )}
            <button
              type="button"
              onClick={() => setShowPrompt((p) => !p)}
              className="px-2 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1 border cursor-pointer"
              style={{ borderColor: 'var(--scrat-border)' }}
            >
              <MessageSquarePlus className="w-3.5 h-3.5" />
              {t('addPrompt')}
            </button>
          </div>

          <div className="flex items-center gap-1.5">
            <label className="flex items-center gap-1.5 text-xs cursor-pointer select-none mr-1">
              <input
                type="checkbox"
                checked={settings.includeScreenshots}
                onChange={(e) =>
                  onUpdateSettings({ ...settings, includeScreenshots: e.target.checked })
                }
                className="accent-[var(--scrat-primary)] cursor-pointer"
              />
              {t('includeScreenshots')}
            </label>
            <button
              type="button"
              disabled={items.length === 0 && !basket?.prompt.trim()}
              onClick={handleCopy}
              className="px-2.5 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1 border cursor-pointer disabled:opacity-45"
              style={{ borderColor: 'var(--scrat-border)' }}
            >
              {copied ? <Check className="w-3.5 h-3.5" /> : <Copy className="w-3.5 h-3.5" />}
              {copied ? t('copied') : t('copy')}
            </button>
            <button
              type="button"
              disabled={items.length === 0 && !basket?.prompt.trim()}
              onClick={() => api.triggerSmartPaste()}
              className="px-2.5 py-1.5 rounded-lg text-xs font-semibold flex items-center gap-1 scrat-primary-btn cursor-pointer disabled:opacity-45"
            >
              <ClipboardPaste className="w-3.5 h-3.5" />
              {t('paste')}
            </button>
          </div>
        </div>
      </footer>

      {annotating && (
        <AnnotationEditor
          item={annotating}
          language={settings.language}
          onClose={() => setAnnotating(null)}
          onSaved={loadAll}
        />
      )}
    </div>
  );
};
