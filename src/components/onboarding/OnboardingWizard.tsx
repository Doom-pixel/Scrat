import React, { useEffect, useState } from 'react';
import { Check, ChevronLeft, ChevronRight, KeyRound, RefreshCw } from 'lucide-react';
import { APP_NAME } from '../../constants/app';
import { getTranslator, type Language } from '../../i18n/translations';
import { api, isTauriRuntime } from '../../lib/tauri';
import type { AppSettings, CliEngineStatus, EngineRef, ThemeMode } from '../../types';
import { ColorThemePicker } from '../common/ColorThemePicker';
import { ScratLogoBadge } from '../icons/AcornIcon';

interface OnboardingWizardProps {
  settings: AppSettings;
  isDark: boolean;
  onUpdateSettings: (next: AppSettings) => Promise<void>;
}

export const OnboardingWizard: React.FC<OnboardingWizardProps> = ({
  settings,
  isDark,
  onUpdateSettings,
}) => {
  const t = getTranslator(settings.language);
  const [step, setStep] = useState<1 | 2 | 3>(1);
  const [cliStatuses, setCliStatuses] = useState<CliEngineStatus[]>([]);
  const [selectedApiId, setSelectedApiId] = useState('openai');
  const [apiKeyDraft, setApiKeyDraft] = useState('');
  const [keySaved, setKeySaved] = useState(false);
  const [apiError, setApiError] = useState<string | null>(null);

  const loadClis = async () => {
    if (!isTauriRuntime()) return;
    try {
      setCliStatuses(await api.detectCliEngines());
    } catch {
      // ignore
    }
  };

  useEffect(() => {
    if (step === 3) loadClis();
  }, [step]);

  const setLanguage = (language: Language) => {
    onUpdateSettings({ ...settings, language });
  };

  const handleUseCli = async (cliId: string) => {
    const cfg = settings.cliConfigs.find((c) => c.id === cliId);
    if (!cfg) return;
    const refEngine: EngineRef = {
      engineType: 'cli',
      engineId: cfg.id,
      model: cfg.command || cfg.name,
    };
    await onUpdateSettings({
      ...settings,
      primaryEngine: refEngine,
      structuringEngine: refEngine,
    });
  };

  const handleSaveAndUseApi = async () => {
    const prov = settings.apiConfigs.find((a) => a.id === selectedApiId);
    if (!prov) return;
    setApiError(null);
    try {
      if (isTauriRuntime() && apiKeyDraft.trim()) {
        await api.setProviderApiKey(prov.id, apiKeyDraft.trim());
        setKeySaved(true);
      }
      const refEngine: EngineRef = {
        engineType: 'api',
        engineId: prov.id,
        model: prov.selectedModel || prov.defaultModel,
      };
      await onUpdateSettings({
        ...settings,
        primaryEngine: refEngine,
        structuringEngine: refEngine,
      });
    } catch (err) {
      setApiError(String(err));
    }
  };

  const handleComplete = async () => {
    await onUpdateSettings({ ...settings, onboardingCompleted: true });
  };

  const activeEngineId = settings.structuringEngine?.engineId || settings.primaryEngine?.engineId;
  const selectedProv = settings.apiConfigs.find((a) => a.id === selectedApiId);

  return (
    <div className="h-screen w-screen scrat-gradient-bg flex items-center justify-center p-6 overflow-y-auto">
      <div className="scrat-card rounded-3xl w-full max-w-2xl p-7 space-y-6 shadow-2xl">
        {/* Header */}
        <div className="flex items-center justify-between gap-4">
          <div className="flex items-center gap-3">
            <ScratLogoBadge size="lg" />
            <div>
              <h1 className="text-lg font-bold tracking-tight">
                {t('onboardingWelcome')}
              </h1>
              <p className="text-xs" style={{ color: 'var(--scrat-text-muted)' }}>
                {t('onboardingSubtitle')}
              </p>
            </div>
          </div>

          <div className="flex items-center gap-1.5">
            {[1, 2, 3].map((n) => (
              <span
                key={n}
                className="h-1.5 rounded-full transition-all"
                style={{
                  width: step === n ? 24 : 8,
                  backgroundColor:
                    step >= n ? 'var(--scrat-primary)' : 'var(--scrat-border)',
                }}
              />
            ))}
          </div>
        </div>

        {/* Step 1: Language */}
        {step === 1 && (
          <div className="space-y-4 py-2">
            <h2 className="text-sm font-semibold">{t('onboardingStep1')}</h2>
            <div className="grid grid-cols-2 gap-3">
              {[
                { id: 'fr' as Language, title: 'Français', sub: 'Interface en français' },
                { id: 'en' as Language, title: 'English', sub: 'English interface' },
              ].map((opt) => {
                const selected = settings.language === opt.id;
                return (
                  <button
                    key={opt.id}
                    type="button"
                    onClick={() => setLanguage(opt.id)}
                    className="p-4 rounded-2xl border text-left transition cursor-pointer flex items-center justify-between"
                    style={{
                      borderColor: selected ? 'var(--scrat-primary)' : 'var(--scrat-border)',
                      background: selected ? 'rgba(var(--scrat-primary-rgb), 0.10)' : 'transparent',
                    }}
                  >
                    <div>
                      <p className="text-sm font-semibold">{opt.title}</p>
                      <p className="text-xs mt-0.5" style={{ color: 'var(--scrat-text-muted)' }}>
                        {opt.sub}
                      </p>
                    </div>
                    {selected && (
                      <span
                        className="w-5 h-5 rounded-full flex items-center justify-center text-white"
                        style={{ backgroundColor: 'var(--scrat-primary)' }}
                      >
                        <Check className="w-3 h-3" strokeWidth={3} />
                      </span>
                    )}
                  </button>
                );
              })}
            </div>
          </div>
        )}

        {/* Step 2: Theme & Colors with Preview */}
        {step === 2 && (
          <div className="space-y-4 py-1">
            <div className="flex items-center justify-between gap-2">
              <h2 className="text-sm font-semibold">{t('onboardingStep2')}</h2>
              <div className="inline-flex rounded-xl p-1 border" style={{ borderColor: 'var(--scrat-border)' }}>
                {(['dark', 'light', 'system'] as ThemeMode[]).map((m) => (
                  <button
                    key={m}
                    type="button"
                    onClick={() => onUpdateSettings({ ...settings, themeMode: m })}
                    className={`px-2.5 py-1 rounded-lg text-xs font-medium cursor-pointer ${
                      settings.themeMode === m ? 'text-white' : ''
                    }`}
                    style={
                      settings.themeMode === m
                        ? { background: 'var(--scrat-primary)' }
                        : undefined
                    }
                  >
                    {m === 'light' ? t('lightMode') : m === 'dark' ? t('darkMode') : t('systemMode')}
                  </button>
                ))}
              </div>
            </div>

            <ColorThemePicker
              language={settings.language}
              primaryColor={settings.primaryColor}
              secondaryColor={settings.secondaryColor}
              isDark={isDark}
              onChangePrimary={(primaryColor) =>
                onUpdateSettings({ ...settings, primaryColor })
              }
              onChangeSecondary={(secondaryColor) =>
                onUpdateSettings({ ...settings, secondaryColor })
              }
            />
          </div>
        )}

        {/* Step 3: AI Setup */}
        {step === 3 && (
          <div className="space-y-4 py-1">
            <div className="flex items-center justify-between">
              <div>
                <h2 className="text-sm font-semibold">{t('onboardingStep3')}</h2>
                <p className="text-xs mt-0.5" style={{ color: 'var(--scrat-text-muted)' }}>
                  {t('onboardingStep3Hint')}
                </p>
              </div>
              <button
                type="button"
                onClick={loadClis}
                className="px-2.5 py-1 rounded-lg text-xs flex items-center gap-1 border cursor-pointer"
                style={{ borderColor: 'var(--scrat-border)' }}
              >
                <RefreshCw className="w-3 h-3" />
                {t('detectClis')}
              </button>
            </div>

            {/* CLI Quick List */}
            <div className="grid grid-cols-1 sm:grid-cols-2 gap-2 max-h-40 overflow-y-auto pr-1">
              {settings.cliConfigs.map((cfg) => {
                const st = cliStatuses.find((s) => s.id === cfg.id);
                const isActive = activeEngineId === cfg.id;
                return (
                  <div
                    key={cfg.id}
                    className="p-2.5 rounded-xl border flex items-center justify-between gap-2"
                    style={{
                      borderColor: isActive ? 'var(--scrat-primary)' : 'var(--scrat-border)',
                    }}
                  >
                    <div className="min-w-0">
                      <p className="text-xs font-semibold truncate">{cfg.name}</p>
                      <p className="text-[11px]" style={{ color: 'var(--scrat-text-muted)' }}>
                        {st?.installed ? t('installed') : t('notFound')}
                      </p>
                    </div>
                    <button
                      type="button"
                      onClick={() => handleUseCli(cfg.id)}
                      className={`px-2.5 py-1 rounded-lg text-[11px] font-medium cursor-pointer shrink-0 ${
                        isActive ? 'text-white' : 'border'
                      }`}
                      style={
                        isActive
                          ? { backgroundColor: 'var(--scrat-primary)' }
                          : { borderColor: 'var(--scrat-border)' }
                      }
                    >
                      {isActive ? t('activeEngine') : t('useEngine')}
                    </button>
                  </div>
                );
              })}
            </div>

            {/* Quick API BYOK */}
            <div className="p-3.5 rounded-2xl border space-y-2.5" style={{ borderColor: 'var(--scrat-border)' }}>
              <div className="flex flex-wrap items-center gap-2">
                <select
                  value={selectedApiId}
                  onChange={(e) => {
                    setSelectedApiId(e.target.value);
                    setKeySaved(false);
                    setApiError(null);
                  }}
                  className="px-2.5 py-1.5 rounded-lg text-xs border"
                  style={{ borderColor: 'var(--scrat-border)' }}
                >
                  {settings.apiConfigs.map((a) => (
                    <option key={a.id} value={a.id}>
                      {a.name}
                    </option>
                  ))}
                </select>
                {selectedProv?.requiresKey && (
                  <input
                    type="password"
                    value={apiKeyDraft}
                    onChange={(e) => setApiKeyDraft(e.target.value)}
                    placeholder="API Key..."
                    className="flex-1 min-w-[140px] px-2.5 py-1.5 rounded-lg text-xs font-mono border bg-transparent"
                    style={{ borderColor: 'var(--scrat-border)' }}
                  />
                )}
                <button
                  type="button"
                  onClick={handleSaveAndUseApi}
                  className="px-3 py-1.5 rounded-lg text-xs font-medium flex items-center gap-1.5 scrat-primary-btn cursor-pointer"
                >
                  {keySaved || activeEngineId === selectedApiId ? (
                    <Check className="w-3.5 h-3.5" />
                  ) : (
                    <KeyRound className="w-3.5 h-3.5" />
                  )}
                  {t('useEngine')}
                </button>
              </div>
              {apiError && (
                <p className="text-[11px] text-red-500 break-words">{apiError}</p>
              )}
            </div>
          </div>
        )}

        {/* Navigation Footer */}
        <div className="flex items-center justify-between pt-2 border-t" style={{ borderColor: 'var(--scrat-border)' }}>
          <div>
            {step > 1 ? (
              <button
                type="button"
                onClick={() => setStep((s) => (s === 3 ? 2 : 1))}
                className="px-3 py-1.5 rounded-xl text-xs font-medium flex items-center gap-1 border cursor-pointer"
                style={{ borderColor: 'var(--scrat-border)' }}
              >
                <ChevronLeft className="w-3.5 h-3.5" />
                {t('back')}
              </button>
            ) : (
              <span className="text-xs" style={{ color: 'var(--scrat-text-muted)' }}>
                {APP_NAME}
              </span>
            )}
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={handleComplete}
              className="px-3 py-1.5 rounded-xl text-xs font-medium cursor-pointer hover:underline"
              style={{ color: 'var(--scrat-text-muted)' }}
            >
              {t('skip')}
            </button>
            {step < 3 ? (
              <button
                type="button"
                onClick={() => setStep((s) => (s === 1 ? 2 : 3))}
                className="px-4 py-1.5 rounded-xl text-xs font-semibold flex items-center gap-1 scrat-primary-btn cursor-pointer"
              >
                {t('next')}
                <ChevronRight className="w-3.5 h-3.5" />
              </button>
            ) : (
              <button
                type="button"
                onClick={handleComplete}
                className="px-4 py-1.5 rounded-xl text-xs font-semibold scrat-accent-gradient cursor-pointer"
              >
                {t('finish')}
              </button>
            )}
          </div>
        </div>
      </div>
    </div>
  );
};
