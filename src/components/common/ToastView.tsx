import React, { useEffect, useState } from 'react';
import { AlertCircle, CheckCircle2, Info, TriangleAlert } from 'lucide-react';
import { safeListen } from '../../lib/tauri';
import type { ToastPayload } from '../../types';

export const ToastView: React.FC = () => {
  const [payload, setPayload] = useState<ToastPayload>({
    title: 'Scrat',
    subtitle: null,
    kind: 'info',
  });

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    safeListen<ToastPayload>('toast-show', (p) => setPayload(p)).then((u) => {
      unlisten = u;
    });
    return () => {
      unlisten?.();
    };
  }, []);

  const Icon =
    payload.kind === 'success'
      ? CheckCircle2
      : payload.kind === 'warning'
        ? TriangleAlert
        : payload.kind === 'error'
          ? AlertCircle
          : Info;

  return (
    <div
      className="h-screen w-screen rounded-xl px-3.5 py-2.5 flex items-center gap-3 relative overflow-hidden select-none"
      style={{
        backgroundColor: 'var(--scrat-surface-solid)',
        border: '1px solid var(--scrat-border)',
      }}
    >
      <div
        className="absolute left-0 top-0 bottom-0 w-1"
        style={{
          background:
            'linear-gradient(180deg, var(--scrat-primary), var(--scrat-secondary))',
        }}
      />
      <div
        className="w-8 h-8 rounded-lg flex items-center justify-center shrink-0"
        style={{
          background: 'rgba(var(--scrat-primary-rgb), 0.14)',
          color: 'var(--scrat-primary)',
        }}
      >
        <Icon className="w-4 h-4" strokeWidth={1.8} />
      </div>
      <div className="min-w-0 flex-1">
        <p className="text-sm font-semibold truncate">{payload.title}</p>
        {payload.subtitle && (
          <p
            className="text-xs truncate"
            style={{ color: 'var(--scrat-text-muted)' }}
          >
            {payload.subtitle}
          </p>
        )}
      </div>
    </div>
  );
};
