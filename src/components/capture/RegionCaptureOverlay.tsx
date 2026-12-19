import React, { useEffect, useRef, useState } from 'react';
import { getTranslator, type Language } from '../../i18n/translations';
import { api, safeListen } from '../../lib/tauri';
import type { PendingCaptureInfo } from '../../types';

interface RegionCaptureOverlayProps {
  language?: Language;
}

export const RegionCaptureOverlay: React.FC<RegionCaptureOverlayProps> = ({
  language = 'fr',
}) => {
  const t = getTranslator(language);
  const [capture, setCapture] = useState<PendingCaptureInfo | null>(null);
  const [dragging, setDragging] = useState(false);
  const [startPt, setStartPt] = useState<{ x: number; y: number } | null>(null);
  const [curPt, setCurPt] = useState<{ x: number; y: number } | null>(null);
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    let mounted = true;
    const syncPending = async () => {
      try {
        const info = await api.getPendingCapture();
        if (mounted && info) {
          setCapture(info);
        }
      } catch {
        // ignore
      }
    };

    syncPending();

    let unlisten: (() => void) | undefined;
    safeListen<PendingCaptureInfo>('capture-ready', (info) => {
      setCapture(info);
      setStartPt(null);
      setCurPt(null);
      setDragging(false);
    }).then((u) => {
      unlisten = u;
    });

    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        api.cancelRegionCapture().catch(() => {});
      }
    };
    const onFocusOrVis = () => {
      if (!capture) {
        syncPending();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    window.addEventListener('focus', onFocusOrVis);
    document.addEventListener('visibilitychange', onFocusOrVis);
    return () => {
      mounted = false;
      unlisten?.();
      window.removeEventListener('keydown', onKeyDown);
      window.removeEventListener('focus', onFocusOrVis);
      document.removeEventListener('visibilitychange', onFocusOrVis);
    };
  }, []);

  const rect =
    startPt && curPt
      ? {
          left: Math.min(startPt.x, curPt.x),
          top: Math.min(startPt.y, curPt.y),
          width: Math.abs(curPt.x - startPt.x),
          height: Math.abs(curPt.y - startPt.y),
        }
      : null;

  const handleMouseDown = (e: React.MouseEvent) => {
    if (e.button !== 0) return;
    setDragging(true);
    setStartPt({ x: e.clientX, y: e.clientY });
    setCurPt({ x: e.clientX, y: e.clientY });
  };

  const handleMouseMove = (e: React.MouseEvent) => {
    if (!dragging) return;
    setCurPt({ x: e.clientX, y: e.clientY });
  };

  const handleMouseUp = async () => {
    if (!dragging || !rect || !capture || !containerRef.current) {
      setDragging(false);
      return;
    }
    setDragging(false);

    if (rect.width < 8 || rect.height < 8) {
      setStartPt(null);
      setCurPt(null);
      return;
    }

    const bounds = containerRef.current.getBoundingClientRect();
    const scaleX = capture.width / bounds.width;
    const scaleY = capture.height / bounds.height;

    await api.confirmRegionCapture({
      x: Math.round(rect.left * scaleX),
      y: Math.round(rect.top * scaleY),
      width: Math.round(rect.width * scaleX),
      height: Math.round(rect.height * scaleY),
    });
  };

  return (
    <div
      ref={containerRef}
      onMouseDown={handleMouseDown}
      onMouseMove={handleMouseMove}
      onMouseUp={handleMouseUp}
      className="h-screen w-screen relative overflow-hidden cursor-crosshair select-none bg-black"
    >
      {capture && (
        <img
          src={capture.imageDataUrl}
          alt="Screen"
          draggable={false}
          className="w-full h-full object-fill pointer-events-none"
        />
      )}

      <div className="absolute inset-0 bg-black/40 pointer-events-none" />

      <div className="absolute top-4 left-1/2 -translate-x-1/2 px-4 py-1.5 rounded-full bg-zinc-900/85 text-white text-xs font-medium shadow-lg pointer-events-none border border-white/15">
        {t('captureInstruction')}
      </div>

      {rect && rect.width > 2 && rect.height > 2 && (
        <div
          className="absolute border-2 pointer-events-none"
          style={{
            left: rect.left,
            top: rect.top,
            width: rect.width,
            height: rect.height,
            borderColor: 'var(--scrat-primary)',
            boxShadow: '0 0 0 9999px rgba(0, 0, 0, 0.45)',
          }}
        >
          <span
            className="absolute -top-7 left-0 px-2 py-0.5 rounded text-[11px] font-mono text-white shadow"
            style={{ background: 'var(--scrat-primary)' }}
          >
            {Math.round(rect.width)} × {Math.round(rect.height)} px
          </span>
        </div>
      )}
    </div>
  );
};
