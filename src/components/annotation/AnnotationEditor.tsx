import React, { useCallback, useEffect, useRef, useState } from 'react';
import {
  ArrowUpRight,
  Eraser,
  Highlighter,
  Pen,
  Redo2,
  Save,
  Square,
  Trash2,
  Type,
  Undo2,
  X,
} from 'lucide-react';
import { getTranslator, type Language } from '../../i18n/translations';
import { api } from '../../lib/tauri';
import type { BasketItem } from '../../types';
import {
  type AnnotationHistoryState,
  type AnnotationOp,
  type AnnotationTool,
  type Point,
  createHistory,
  parseAnnotationsJson,
  pushAnnotationOp,
  redoAnnotation,
  serializeAnnotations,
  undoAnnotation,
} from './annotationModel';

interface AnnotationEditorProps {
  item: BasketItem;
  language?: Language;
  onClose: () => void;
  onSaved: () => void;
}

const SWATCHES = ['#EF4444', '#F59E0B', '#10B981', '#3B82F6', '#7C3AED', '#FFFFFF', '#18181B'];
const THICKNESSES = [2, 4, 7];

function drawArrow(
  ctx: CanvasRenderingContext2D,
  start: Point,
  end: Point,
  color: string,
  width: number
) {
  const headLen = Math.max(12, width * 3.5);
  const angle = Math.atan2(end.y - start.y, end.x - start.x);
  ctx.save();
  ctx.strokeStyle = color;
  ctx.fillStyle = color;
  ctx.lineWidth = width;
  ctx.lineCap = 'round';
  ctx.beginPath();
  ctx.moveTo(start.x, start.y);
  ctx.lineTo(end.x, end.y);
  ctx.stroke();

  ctx.beginPath();
  ctx.moveTo(end.x, end.y);
  ctx.lineTo(
    end.x - headLen * Math.cos(angle - Math.PI / 6),
    end.y - headLen * Math.sin(angle - Math.PI / 6)
  );
  ctx.lineTo(
    end.x - headLen * Math.cos(angle + Math.PI / 6),
    end.y - headLen * Math.sin(angle + Math.PI / 6)
  );
  ctx.closePath();
  ctx.fill();
  ctx.restore();
}

function applyPixelateBlur(
  ctx: CanvasRenderingContext2D,
  x: number,
  y: number,
  w: number,
  h: number
) {
  const rx = Math.max(0, Math.round(Math.min(x, x + w)));
  const ry = Math.max(0, Math.round(Math.min(y, y + h)));
  const rw = Math.max(1, Math.round(Math.abs(w)));
  const rh = Math.max(1, Math.round(Math.abs(h)));
  const cw = ctx.canvas.width;
  const ch = ctx.canvas.height;
  const clampedW = Math.min(rw, cw - rx);
  const clampedH = Math.min(rh, ch - ry);
  if (clampedW <= 0 || clampedH <= 0) return;

  const imgData = ctx.getImageData(rx, ry, clampedW, clampedH);
  const data = imgData.data;
  const block = 12;

  for (let by = 0; by < clampedH; by += block) {
    for (let bx = 0; bx < clampedW; bx += block) {
      let r = 0;
      let g = 0;
      let b = 0;
      let count = 0;
      const bw = Math.min(block, clampedW - bx);
      const bh = Math.min(block, clampedH - by);
      for (let py = 0; py < bh; py++) {
        for (let px = 0; px < bw; px++) {
          const i = ((by + py) * clampedW + (bx + px)) * 4;
          r += data[i];
          g += data[i + 1];
          b += data[i + 2];
          count++;
        }
      }
      const ar = Math.round(r / count);
      const ag = Math.round(g / count);
      const ab = Math.round(b / count);
      for (let py = 0; py < bh; py++) {
        for (let px = 0; px < bw; px++) {
          const i = ((by + py) * clampedW + (bx + px)) * 4;
          data[i] = ar;
          data[i + 1] = ag;
          data[i + 2] = ab;
        }
      }
    }
  }
  ctx.putImageData(imgData, rx, ry);
}

function renderOp(ctx: CanvasRenderingContext2D, op: AnnotationOp) {
  if (op.tool === 'blur') {
    applyPixelateBlur(ctx, op.x, op.y, op.width, op.height);
    return;
  }
  if (op.tool === 'arrow') {
    drawArrow(ctx, op.start, op.end, op.color, op.strokeWidth);
    return;
  }
  if (op.tool === 'rect') {
    ctx.save();
    ctx.strokeStyle = op.color;
    ctx.lineWidth = op.strokeWidth;
    ctx.strokeRect(op.x, op.y, op.width, op.height);
    ctx.restore();
    return;
  }
  if (op.tool === 'text') {
    ctx.save();
    const fontSize = Math.max(15, op.strokeWidth * 4 + 8);
    ctx.font = `600 ${fontSize}px Inter, sans-serif`;
    const metrics = ctx.measureText(op.text);
    const padX = 6;
    const padY = 4;
    ctx.fillStyle = 'rgba(0, 0, 0, 0.58)';
    ctx.fillRect(op.x - padX, op.y - fontSize, metrics.width + padX * 2, fontSize + padY * 2);
    ctx.fillStyle = op.color;
    ctx.fillText(op.text, op.x, op.y);
    ctx.restore();
    return;
  }
  if (op.tool === 'pen' || op.tool === 'highlighter') {
    if (op.points.length < 2) return;
    ctx.save();
    ctx.strokeStyle = op.color;
    ctx.lineWidth = op.tool === 'highlighter' ? op.strokeWidth * 3.5 : op.strokeWidth;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    ctx.globalAlpha = op.tool === 'highlighter' ? 0.36 : 1;
    ctx.beginPath();
    ctx.moveTo(op.points[0].x, op.points[0].y);
    for (let i = 1; i < op.points.length; i++) {
      ctx.lineTo(op.points[i].x, op.points[i].y);
    }
    ctx.stroke();
    ctx.restore();
  }
}

export const AnnotationEditor: React.FC<AnnotationEditorProps> = ({
  item,
  language = 'fr',
  onClose,
  onSaved,
}) => {
  const t = getTranslator(language);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const imgRef = useRef<HTMLImageElement | null>(null);
  const inputRef = useRef<HTMLInputElement>(null);

  const [tool, setTool] = useState<AnnotationTool>('arrow');
  const [color, setColor] = useState<string>('#EF4444');
  const [strokeWidth, setStrokeWidth] = useState<number>(4);
  const [caption, setCaption] = useState<string>(item.caption ?? '');
  const [history, setHistory] = useState<AnnotationHistoryState>(() =>
    createHistory(parseAnnotationsJson(item.annotationsJson))
  );
  const historyRef = useRef(history);
  historyRef.current = history;
  const [draftOp, setDraftOp] = useState<AnnotationOp | null>(null);
  const [textInput, setTextInput] = useState<{
    x: number;
    y: number;
    leftPct: number;
    topPct: number;
    value: string;
  } | null>(null);
  const textInputRef = useRef<typeof textInput>(null);
  const [saving, setSaving] = useState(false);
  const [loadError, setLoadError] = useState<string | null>(null);

  const applyHistory = useCallback(
    (updater: (h: AnnotationHistoryState) => AnnotationHistoryState) => {
      const next = updater(historyRef.current);
      historyRef.current = next;
      setHistory(next);
    },
    []
  );

  const setPendingText = useCallback((next: typeof textInput) => {
    textInputRef.current = next;
    setTextInput(next);
  }, []);

  const redraw = useCallback((ops: AnnotationOp[], preview: AnnotationOp | null) => {
    const canvas = canvasRef.current;
    const img = imgRef.current;
    if (!canvas || !img) return;
    const ctx = canvas.getContext('2d');
    if (!ctx) return;
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.drawImage(img, 0, 0);
    for (const op of ops) {
      renderOp(ctx, op);
    }
    if (preview) {
      renderOp(ctx, preview);
    }
  }, []);

  useEffect(() => {
    let active = true;
    const path = item.originalImagePath || item.annotatedImagePath;
    if (!path) {
      setLoadError('Image path missing.');
      return;
    }
    api
      .readImageDataUrl(path)
      .then((dataUrl) => {
        if (!active) return;
        const img = new Image();
        img.onload = () => {
          if (!active) return;
          imgRef.current = img;
          const canvas = canvasRef.current;
          if (canvas) {
            canvas.width = img.naturalWidth;
            canvas.height = img.naturalHeight;
            redraw(history.ops, null);
          }
        };
        img.src = dataUrl;
      })
      .catch((err) => {
        if (active) setLoadError(String(err));
      });
    return () => {
      active = false;
    };
  }, [item.id, item.originalImagePath, item.annotatedImagePath]);

  useEffect(() => {
    redraw(history.ops, draftOp);
  }, [history.ops, draftOp, redraw]);

  const isEditingText = textInput !== null;
  useEffect(() => {
    if (isEditingText) {
      inputRef.current?.focus();
    }
  }, [isEditingText]);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (textInputRef.current) return;
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'z') {
        e.preventDefault();
        if (e.shiftKey) {
          applyHistory((h) => redoAnnotation(h));
        } else {
          applyHistory((h) => undoAnnotation(h));
        }
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'y') {
        e.preventDefault();
        applyHistory((h) => redoAnnotation(h));
      } else if (e.key === 'Escape') {
        onClose();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [onClose, applyHistory]);

  const commitText = useCallback((): AnnotationOp[] => {
    const current = textInputRef.current;
    if (!current) return historyRef.current.ops;
    textInputRef.current = null;
    setTextInput(null);
    if (current.value.trim()) {
      const next = pushAnnotationOp(historyRef.current, {
        id: crypto.randomUUID(),
        tool: 'text',
        color,
        strokeWidth,
        x: current.x,
        y: current.y,
        text: current.value.trim(),
      });
      historyRef.current = next;
      setHistory(next);
      return next.ops;
    }
    return historyRef.current.ops;
  }, [color, strokeWidth]);

  const cancelText = useCallback(() => {
    textInputRef.current = null;
    setTextInput(null);
  }, []);

  const getCanvasPoint = (e: React.MouseEvent<HTMLCanvasElement>): Point => {
    const canvas = canvasRef.current!;
    const rect = canvas.getBoundingClientRect();
    return {
      x: ((e.clientX - rect.left) / rect.width) * canvas.width,
      y: ((e.clientY - rect.top) / rect.height) * canvas.height,
    };
  };

  const handleMouseDown = (e: React.MouseEvent<HTMLCanvasElement>) => {
    if (e.button !== 0 || !imgRef.current) return;
    // Prevent the browser's default mousedown focus handling from stealing
    // focus from the inline text input we are about to render.
    e.preventDefault();
    const canvas = canvasRef.current!;
    const pt = getCanvasPoint(e);

    if (textInputRef.current) {
      commitText();
    }

    if (tool === 'text') {
      const leftPct = (pt.x / canvas.width) * 100;
      const topPct = (pt.y / canvas.height) * 100;
      setPendingText({ x: pt.x, y: pt.y, leftPct, topPct, value: '' });
      return;
    }

    const id = crypto.randomUUID();
    if (tool === 'arrow') {
      setDraftOp({ id, tool: 'arrow', color, strokeWidth, start: pt, end: pt });
    } else if (tool === 'rect') {
      setDraftOp({ id, tool: 'rect', color, strokeWidth, x: pt.x, y: pt.y, width: 0, height: 0 });
    } else if (tool === 'blur') {
      setDraftOp({ id, tool: 'blur', x: pt.x, y: pt.y, width: 0, height: 0 });
    } else {
      setDraftOp({ id, tool, color, strokeWidth, points: [pt] });
    }
  };

  const handleMouseMove = (e: React.MouseEvent<HTMLCanvasElement>) => {
    if (!draftOp) return;
    const pt = getCanvasPoint(e);
    if (draftOp.tool === 'arrow') {
      setDraftOp({ ...draftOp, end: pt });
    } else if (draftOp.tool === 'rect' || draftOp.tool === 'blur') {
      setDraftOp({
        ...draftOp,
        width: pt.x - draftOp.x,
        height: pt.y - draftOp.y,
      });
    } else if (draftOp.tool === 'pen' || draftOp.tool === 'highlighter') {
      setDraftOp({ ...draftOp, points: [...draftOp.points, pt] });
    }
  };

  const handleMouseUp = () => {
    if (!draftOp) return;
    const finished = draftOp;
    setDraftOp(null);
    if (
      (finished.tool === 'rect' || finished.tool === 'blur') &&
      (Math.abs(finished.width) < 4 || Math.abs(finished.height) < 4)
    ) {
      return;
    }
    applyHistory((h) => pushAnnotationOp(h, finished));
  };

  const handleSave = async () => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    setSaving(true);
    try {
      const ops = commitText();
      redraw(ops, null);
      const dataUrl = canvas.toDataURL('image/png');
      await api.saveAnnotatedCapture({
        itemId: item.id,
        annotationsJson: serializeAnnotations(ops),
        flattenedPngBase64: dataUrl,
        caption: caption.trim() || null,
      });
      onSaved();
      onClose();
    } finally {
      setSaving(false);
    }
  };

  const tools: { id: AnnotationTool; label: string; icon: React.ReactNode }[] = [
    { id: 'arrow', label: t('toolArrow'), icon: <ArrowUpRight className="w-4 h-4" /> },
    { id: 'rect', label: t('toolRect'), icon: <Square className="w-4 h-4" /> },
    { id: 'text', label: t('toolText'), icon: <Type className="w-4 h-4" /> },
    { id: 'pen', label: t('toolPen'), icon: <Pen className="w-4 h-4" /> },
    { id: 'highlighter', label: t('toolHighlighter'), icon: <Highlighter className="w-4 h-4" /> },
    { id: 'blur', label: t('toolBlur'), icon: <Eraser className="w-4 h-4" /> },
  ];

  return (
    <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/65 backdrop-blur-sm p-4">
      <div className="scrat-card rounded-2xl w-full max-w-5xl max-h-[92vh] flex flex-col overflow-hidden shadow-2xl">
        {/* Toolbar */}
        <div
          className="px-4 py-2.5 flex flex-wrap items-center justify-between gap-3 border-b"
          style={{ borderColor: 'var(--scrat-border)' }}
        >
          <div className="flex items-center gap-1">
            {tools.map((tl) => {
              const active = tool === tl.id;
              return (
                <button
                  key={tl.id}
                  type="button"
                  title={tl.label}
                  onClick={() => {
                    if (textInputRef.current) commitText();
                    setTool(tl.id);
                  }}
                  className={`px-2.5 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 cursor-pointer transition ${
                    active ? 'text-white' : 'hover:bg-black/5 dark:hover:bg-white/5'
                  }`}
                  style={active ? { background: 'var(--scrat-primary)' } : undefined}
                >
                  {tl.icon}
                  <span className="hidden sm:inline">{tl.label}</span>
                </button>
              );
            })}
          </div>

          <div className="flex items-center gap-3">
            <div className="flex items-center gap-1">
              {SWATCHES.map((c) => (
                <button
                  key={c}
                  type="button"
                  onClick={() => setColor(c)}
                  className={`w-5 h-5 rounded-full cursor-pointer border transition-transform ${
                    color === c ? 'scale-125 ring-2 ring-offset-1' : 'opacity-85 hover:opacity-100'
                  }`}
                  style={{ backgroundColor: c, borderColor: 'var(--scrat-border)' }}
                  aria-label={c}
                />
              ))}
            </div>

            <div className="flex items-center gap-1 border-l pl-2" style={{ borderColor: 'var(--scrat-border)' }}>
              {THICKNESSES.map((w) => (
                <button
                  key={w}
                  type="button"
                  onClick={() => setStrokeWidth(w)}
                  className={`w-7 h-7 rounded-lg flex items-center justify-center cursor-pointer ${
                    strokeWidth === w ? 'bg-black/10 dark:bg-white/15' : 'hover:bg-black/5'
                  }`}
                >
                  <span className="rounded-full bg-current" style={{ width: w + 3, height: w + 3 }} />
                </button>
              ))}
            </div>

            <div className="flex items-center gap-1 border-l pl-2" style={{ borderColor: 'var(--scrat-border)' }}>
              <button
                type="button"
                onClick={() => applyHistory((h) => undoAnnotation(h))}
                disabled={history.ops.length === 0}
                title={t('undo')}
                className="p-1.5 rounded-lg disabled:opacity-35 hover:bg-black/5 dark:hover:bg-white/5 cursor-pointer"
              >
                <Undo2 className="w-4 h-4" />
              </button>
              <button
                type="button"
                onClick={() => applyHistory((h) => redoAnnotation(h))}
                disabled={history.redoStack.length === 0}
                title={t('redo')}
                className="p-1.5 rounded-lg disabled:opacity-35 hover:bg-black/5 dark:hover:bg-white/5 cursor-pointer"
              >
                <Redo2 className="w-4 h-4" />
              </button>
              <button
                type="button"
                onClick={() => applyHistory(() => createHistory([]))}
                disabled={history.ops.length === 0}
                title={t('clearAll')}
                className="p-1.5 rounded-lg disabled:opacity-35 hover:bg-black/5 dark:hover:bg-white/5 cursor-pointer"
              >
                <Trash2 className="w-4 h-4" />
              </button>
            </div>
          </div>
        </div>

        {/* Canvas viewport */}
        <div className="flex-1 overflow-auto p-4 flex items-center justify-center bg-black/10 dark:bg-black/40 relative">
          {loadError ? (
            <p className="text-sm text-red-500">{loadError}</p>
          ) : (
            <div className="relative inline-block">
              <canvas
                ref={canvasRef}
                onMouseDown={handleMouseDown}
                onMouseMove={handleMouseMove}
                onMouseUp={handleMouseUp}
                className={`max-w-full max-h-[62vh] rounded-lg shadow-md block ${
                  tool === 'text' ? 'cursor-text' : 'cursor-crosshair'
                }`}
              />
              {textInput && (
                <input
                  ref={inputRef}
                  type="text"
                  autoFocus
                  value={textInput.value}
                  onChange={(e) => {
                    const next = { ...textInput, value: e.target.value };
                    textInputRef.current = next;
                    setTextInput(next);
                  }}
                  onBlur={() => commitText()}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') {
                      e.preventDefault();
                      e.stopPropagation();
                      commitText();
                    } else if (e.key === 'Escape') {
                      e.preventDefault();
                      e.stopPropagation();
                      cancelText();
                    } else if (
                      (e.ctrlKey || e.metaKey) &&
                      ['z', 'y'].includes(e.key.toLowerCase())
                    ) {
                      e.stopPropagation();
                    }
                  }}
                  placeholder={t('textInputPlaceholder')}
                  className="absolute z-20 px-2.5 py-1 rounded-lg text-sm font-semibold shadow-lg outline-none min-w-[160px]"
                  style={{
                    left: `${textInput.leftPct}%`,
                    top: `${textInput.topPct}%`,
                    transform: 'translateY(-75%)',
                    backgroundColor: 'rgba(15, 17, 22, 0.85)',
                    color,
                    border: `1.5px solid ${color}`,
                  }}
                />
              )}
            </div>
          )}
        </div>

        {/* Footer */}
        <div
          className="px-4 py-3 flex flex-wrap items-center justify-between gap-3 border-t"
          style={{ borderColor: 'var(--scrat-border)' }}
        >
          <input
            type="text"
            value={caption}
            onChange={(e) => setCaption(e.target.value)}
            placeholder={t('captionPlaceholder')}
            className="flex-1 min-w-[220px] px-3 py-1.5 rounded-lg text-sm border bg-transparent"
            style={{ borderColor: 'var(--scrat-border)' }}
          />
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={onClose}
              className="px-3 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 border cursor-pointer"
              style={{ borderColor: 'var(--scrat-border)' }}
            >
              <X className="w-3.5 h-3.5" />
              {t('cancel')}
            </button>
            <button
              type="button"
              disabled={saving}
              onClick={handleSave}
              className="px-4 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 scrat-accent-gradient cursor-pointer disabled:opacity-50"
            >
              <Save className="w-3.5 h-3.5" />
              {saving ? t('saving') : t('save')}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
