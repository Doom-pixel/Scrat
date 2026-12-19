import React from 'react';
import { Check } from 'lucide-react';
import { PALETTE_LIST, PALETTES } from '../../constants/theme';
import { getTranslator, type Language } from '../../i18n/translations';
import type { PaletteId } from '../../types';
import { AcornIcon } from '../icons/AcornIcon';

interface ColorThemePickerProps {
  language: Language;
  primaryColor: PaletteId;
  secondaryColor: PaletteId;
  isDark: boolean;
  onChangePrimary: (id: PaletteId) => void;
  onChangeSecondary: (id: PaletteId) => void;
}

export const ColorThemePicker: React.FC<ColorThemePickerProps> = ({
  language,
  primaryColor,
  secondaryColor,
  isDark,
  onChangePrimary,
  onChangeSecondary,
}) => {
  const t = getTranslator(language);
  const pObj = PALETTES[primaryColor] ?? PALETTES.green;
  const sObj = PALETTES[secondaryColor] ?? PALETTES.slate;
  const pHex = isDark ? pObj.dark : pObj.light;
  const sHex = isDark ? sObj.dark : sObj.light;

  const renderPaletteGrid = (
    selectedId: PaletteId,
    onSelect: (id: PaletteId) => void
  ) => (
    <div className="grid grid-cols-3 gap-2">
      {PALETTE_LIST.map((pal) => {
        const selected = selectedId === pal.id;
        const hex = isDark ? pal.dark : pal.light;
        const label = language === 'en' ? pal.labelEn : pal.labelFr;
        return (
          <button
            key={pal.id}
            type="button"
            onClick={() => onSelect(pal.id)}
            className={`px-2.5 py-2 rounded-xl text-xs font-medium flex items-center justify-between gap-2 border cursor-pointer transition ${
              selected ? 'shadow-sm' : 'opacity-80 hover:opacity-100'
            }`}
            style={{
              borderColor: selected ? hex : 'var(--scrat-border)',
              background: selected ? `rgba(${isDark ? '255,255,255,0.06' : '0,0,0,0.03'})` : 'transparent',
            }}
          >
            <div className="flex items-center gap-2 min-w-0">
              <span
                className="w-4 h-4 rounded-full shrink-0 flex items-center justify-center text-white"
                style={{ backgroundColor: hex }}
              >
                {selected && <Check className="w-2.5 h-2.5" strokeWidth={3} />}
              </span>
              <span className="truncate">{label}</span>
            </div>
          </button>
        );
      })}
    </div>
  );

  return (
    <div className="space-y-4">
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <div className="space-y-2">
          <p className="text-xs font-medium">{t('primaryColor')}</p>
          {renderPaletteGrid(primaryColor, onChangePrimary)}
        </div>
        <div className="space-y-2">
          <p className="text-xs font-medium">{t('secondaryColor')}</p>
          {renderPaletteGrid(secondaryColor, onChangeSecondary)}
        </div>
      </div>

      {/* Live Preview Mini-Card */}
      <div className="space-y-1.5">
        <p className="text-[11px] font-medium" style={{ color: 'var(--scrat-text-muted)' }}>
          {t('livePreview')}
        </p>
        <div
          className="rounded-xl p-3 border flex items-center justify-between gap-3"
          style={{
            borderColor: 'var(--scrat-border)',
            background: `linear-gradient(135deg, ${pHex}20 0%, transparent 50%, ${sHex}22 100%)`,
          }}
        >
          <div className="flex items-center gap-2.5">
            <div
              className="w-7 h-7 rounded-lg flex items-center justify-center border"
              style={{
                backgroundColor: '#1B1E20',
                borderColor: 'rgba(255,255,255,0.14)',
              }}
            >
              <AcornIcon className="w-5 h-5" />
            </div>
            <div>
              <p className="text-xs font-semibold">Scrat</p>
              <p className="text-[11px]" style={{ color: 'var(--scrat-text-muted)' }}>
                {language === 'en' ? pObj.labelEn : pObj.labelFr} + {language === 'en' ? sObj.labelEn : sObj.labelFr}
              </p>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <span
              className="px-2.5 py-1 rounded-lg text-[11px] font-semibold text-white"
              style={{ backgroundColor: pHex }}
            >
              {t('generateContext')}
            </span>
          </div>
        </div>
      </div>
    </div>
  );
};
