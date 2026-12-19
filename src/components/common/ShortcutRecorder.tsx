import React, { useEffect, useState } from 'react';
import { Keyboard, RotateCcw } from 'lucide-react';
import { getTranslator, type Language } from '../../i18n/translations';

interface ShortcutRecorderProps {
  value: string;
  language: Language;
  onChange: (nextShortcut: string) => void;
}

function keyEventToToken(e: KeyboardEvent): string | null {
  if (['Control', 'Shift', 'Alt', 'Meta', 'AltGraph'].includes(e.key)) return null;
  if (e.code === 'Space') return 'Space';
  if (/^[a-zA-Z]$/.test(e.key)) return e.key.toUpperCase();
  if (e.code.startsWith('Key')) return e.code.slice(3).toUpperCase();
  if (e.code.startsWith('Digit')) return e.code.slice(5);
  if (/^F([1-9]|1[0-2])$/.test(e.key)) return e.key.toUpperCase();
  if (e.key === 'Tab') return 'Tab';
  if (e.key === 'Enter') return 'Enter';
  if (e.key === '`') return 'BackQuote';
  if (e.key.length === 1) return e.key.toUpperCase();
  return null;
}

export const ShortcutRecorder: React.FC<ShortcutRecorderProps> = ({
  value,
  language,
  onChange,
}) => {
  const t = getTranslator(language);
  const [recording, setRecording] = useState(false);

  useEffect(() => {
    if (!recording) return;
    const onKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === 'Escape') {
        setRecording(false);
        return;
      }
      const token = keyEventToToken(e);
      if (!token) return;
      const parts: string[] = [];
      if (e.ctrlKey) parts.push('Ctrl');
      if (e.altKey) parts.push('Alt');
      if (e.shiftKey) parts.push('Shift');
      if (e.metaKey) parts.push('Meta');
      parts.push(token);
      onChange(parts.join('+'));
      setRecording(false);
    };
    window.addEventListener('keydown', onKeyDown, true);
    return () => window.removeEventListener('keydown', onKeyDown, true);
  }, [recording, onChange]);

  return (
    <div className="flex items-center gap-2">
      <button
        type="button"
        onClick={() => setRecording((r) => !r)}
        className={`px-3 py-1.5 rounded-lg text-xs font-mono flex items-center gap-2 border cursor-pointer transition ${
          recording ? 'ring-2 ring-[var(--scrat-primary)]' : ''
        }`}
        style={{
          borderColor: recording ? 'var(--scrat-primary)' : 'var(--scrat-border)',
          backgroundColor: 'var(--scrat-surface-solid)',
          color: 'var(--scrat-text)',
        }}
      >
        <Keyboard className="w-3.5 h-3.5 opacity-70" />
        <span>{recording ? t('shortcutPressPrompt') : value || t('shortcutClickToRecord')}</span>
      </button>
      {value !== 'Alt+Space' && (
        <button
          type="button"
          onClick={() => onChange('Alt+Space')}
          title={t('shortcutReset')}
          className="p-1.5 rounded-lg border cursor-pointer hover:bg-black/5 dark:hover:bg-white/5"
          style={{ borderColor: 'var(--scrat-border)' }}
        >
          <RotateCcw className="w-3.5 h-3.5" />
        </button>
      )}
    </div>
  );
};
