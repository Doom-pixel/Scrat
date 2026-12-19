import React, { useEffect, useState } from 'react';
import {
  ArrowLeft,
  Check,
  ImageOff,
  KeyRound,
  Play,
  RefreshCw,
  Search,
  Sparkles,
  Trash2,
} from 'lucide-react';
import { getTranslator, type Language } from '../../i18n/translations';
import { formatCompactTokens, formatUsd } from '../../lib/cost';
import { api, isTauriRuntime } from '../../lib/tauri';
import { isModelNameTextOnly } from '../../lib/vision';
import type {
  ApiProviderStatus,
  AppSettings,
  CliEngineStatus,
  EngineRef,
  EngineTestResult,
  ThemeMode,
  UsageSummary,
} from '../../types';
import { ColorThemePicker } from '../common/ColorThemePicker';
import { ShortcutRecorder } from '../common/ShortcutRecorder';

interface SettingsPageProps {
  settings: AppSettings;
  usage: UsageSummary | null;
  isDark: boolean;
  onUpdateSettings: (next: AppSettings) => Promise<void>;
  onRefreshUsage: () => Promise<void>;
  onBack: () => void;
}

const FORMAT_SUGGESTIONS = ['Markdown', 'XML', 'JSON', 'Texte brut'];

export const SettingsPage: React.FC<SettingsPageProps> = ({
  settings,
  usage,
  isDark,
  onUpdateSettings,
  onRefreshUsage,
  onBack,
}) => {
  const t = getTranslator(settings.language);
  const [aiTab, setAiTab] = useState<'cli' | 'api' | 'costs' | 'routing'>('cli');
  const [cliStatuses, setCliStatuses] = useState<CliEngineStatus[]>([]);
  const [apiStatuses, setApiStatuses] = useState<ApiProviderStatus[]>([]);
  const [keyDrafts, setKeyDrafts] = useState<Record<string, string>>({});
  const [discoveredModels, setDiscoveredModels] = useState<Record<string, string[]>>({});
  const [testResults, setTestResults] = useState<Record<string, EngineTestResult>>({});
  const [busyId, setBusyId] = useState<string | null>(null);

  const loadEngines = async () => {
    if (!isTauriRuntime()) return;
    try {
      const [clis, apis] = await Promise.all([
        api.detectCliEngines(),
        api.listApiProviderStatuses(),
      ]);
      setCliStatuses(clis);
      setApiStatuses(apis);
    } catch {
      // ignore
    }
  };

  useEffect(() => {
    loadEngines();
  }, []);

  const activeEngine = settings.structuringEngine || settings.primaryEngine;

  const handleUseCli = async (cliId: string) => {
    const cfg = settings.cliConfigs.find((c) => c.id === cliId);
    if (!cfg) return;
    const refEngine: EngineRef = {
      engineType: 'cli',
      engineId: cfg.id,
      model: cfg.selectedModel || '',
    };
    await onUpdateSettings({
      ...settings,
      primaryEngine: refEngine,
      structuringEngine: refEngine,
    });
  };

  const handleDiscoverCliModels = async (cliId: string) => {
    setBusyId(cliId);
    try {
      const models = await api.discoverCliModels(cliId);
      setDiscoveredModels((m) => ({ ...m, [`cli:${cliId}`]: models }));
      setTestResults((tr) => ({
        ...tr,
        [cliId]: {
          ok: true,
          message: `${models.length} model(s)`,
          latencyMs: 0,
        },
      }));
    } catch (err) {
      setTestResults((tr) => ({
        ...tr,
        [cliId]: { ok: false, message: String(err), latencyMs: 0 },
      }));
    } finally {
      setBusyId(null);
    }
  };

  const updateCliModel = (cliId: string, model: string) => {
    const nextCliConfigs = settings.cliConfigs.map((c) =>
      c.id === cliId ? { ...c, selectedModel: model } : c
    );
    const nextPrimary =
      settings.primaryEngine?.engineType === 'cli' &&
      settings.primaryEngine.engineId === cliId
        ? { ...settings.primaryEngine, model }
        : settings.primaryEngine;
    const nextStruct =
      settings.structuringEngine?.engineType === 'cli' &&
      settings.structuringEngine.engineId === cliId
        ? { ...settings.structuringEngine, model }
        : settings.structuringEngine;
    onUpdateSettings({
      ...settings,
      cliConfigs: nextCliConfigs,
      primaryEngine: nextPrimary,
      structuringEngine: nextStruct,
    });
  };

  const updateApiModel = (providerId: string, model: string) => {
    const nextApiConfigs = settings.apiConfigs.map((a) =>
      a.id === providerId ? { ...a, selectedModel: model } : a
    );
    const nextPrimary =
      settings.primaryEngine?.engineType === 'api' &&
      settings.primaryEngine.engineId === providerId
        ? { ...settings.primaryEngine, model }
        : settings.primaryEngine;
    const nextStruct =
      settings.structuringEngine?.engineType === 'api' &&
      settings.structuringEngine.engineId === providerId
        ? { ...settings.structuringEngine, model }
        : settings.structuringEngine;
    onUpdateSettings({
      ...settings,
      apiConfigs: nextApiConfigs,
      primaryEngine: nextPrimary,
      structuringEngine: nextStruct,
    });
  };

  const ensureDraftKeySaved = async (providerId: string): Promise<boolean> => {
    const draft = (keyDrafts[providerId] ?? '').trim();
    if (!draft) return true;
    try {
      await api.setProviderApiKey(providerId, draft);
      setKeyDrafts((d) => ({ ...d, [providerId]: '' }));
      await loadEngines();
      return true;
    } catch (err) {
      setTestResults((tr) => ({
        ...tr,
        [providerId]: { ok: false, message: String(err), latencyMs: 0 },
      }));
      return false;
    }
  };

  const handleUseApi = async (providerId: string) => {
    const prov = settings.apiConfigs.find((a) => a.id === providerId);
    if (!prov) return;
    setBusyId(providerId);
    try {
      const savedOk = await ensureDraftKeySaved(providerId);
      if (!savedOk) return;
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
      setTestResults((tr) => ({
        ...tr,
        [providerId]: { ok: false, message: String(err), latencyMs: 0 },
      }));
    } finally {
      setBusyId(null);
    }
  };

  const handleTestCli = async (id: string) => {
    setBusyId(id);
    try {
      const res = await api.testCliEngine(id);
      setTestResults((tr) => ({ ...tr, [id]: res }));
    } catch (err) {
      setTestResults((tr) => ({
        ...tr,
        [id]: { ok: false, message: String(err), latencyMs: 0 },
      }));
    } finally {
      setBusyId(null);
    }
  };

  const handleSaveKey = async (providerId: string) => {
    const val = (keyDrafts[providerId] ?? '').trim();
    if (!val) return;
    setBusyId(providerId);
    try {
      await api.setProviderApiKey(providerId, val);
      setKeyDrafts((d) => ({ ...d, [providerId]: '' }));
      await loadEngines();
      setTestResults((tr) => ({
        ...tr,
        [providerId]: { ok: true, message: t('keySaved'), latencyMs: 0 },
      }));
    } catch (err) {
      setTestResults((tr) => ({
        ...tr,
        [providerId]: { ok: false, message: String(err), latencyMs: 0 },
      }));
    } finally {
      setBusyId(null);
    }
  };

  const handleDeleteKey = async (providerId: string) => {
    setBusyId(providerId);
    try {
      await api.deleteProviderApiKey(providerId);
      setKeyDrafts((d) => ({ ...d, [providerId]: '' }));
      await loadEngines();
    } catch (err) {
      setTestResults((tr) => ({
        ...tr,
        [providerId]: { ok: false, message: String(err), latencyMs: 0 },
      }));
    } finally {
      setBusyId(null);
    }
  };

  const handleDiscoverModels = async (providerId: string) => {
    setBusyId(providerId);
    try {
      const savedOk = await ensureDraftKeySaved(providerId);
      if (!savedOk) return;
      const models = await api.discoverApiModels(providerId);
      setDiscoveredModels((m) => ({ ...m, [providerId]: models }));
      const prov = settings.apiConfigs.find((a) => a.id === providerId);
      if (prov && models.length > 0 && !prov.selectedModel.trim()) {
        updateApiModel(providerId, models[0]);
      }
      setTestResults((tr) => ({
        ...tr,
        [providerId]: {
          ok: true,
          message: `${models.length} model(s)`,
          latencyMs: 0,
        },
      }));
    } catch (err) {
      setTestResults((tr) => ({
        ...tr,
        [providerId]: { ok: false, message: String(err), latencyMs: 0 },
      }));
    } finally {
      setBusyId(null);
    }
  };

  const handleTestApi = async (providerId: string) => {
    setBusyId(providerId);
    try {
      const savedOk = await ensureDraftKeySaved(providerId);
      if (!savedOk) return;
      const res = await api.testApiProvider(providerId);
      setTestResults((tr) => ({ ...tr, [providerId]: res }));
    } catch (err) {
      setTestResults((tr) => ({
        ...tr,
        [providerId]: { ok: false, message: String(err), latencyMs: 0 },
      }));
    } finally {
      setBusyId(null);
    }
  };

  const allEngineOptions: { label: string; value: string; ref: EngineRef }[] = [
    ...settings.cliConfigs.map((c) => ({
      label: `CLI · ${c.name}`,
      value: `cli:${c.id}`,
      ref: { engineType: 'cli' as const, engineId: c.id, model: c.command || c.name },
    })),
    ...settings.apiConfigs.map((a) => ({
      label: `API · ${a.name} (${a.selectedModel || a.defaultModel})`,
      value: `api:${a.id}`,
      ref: {
        engineType: 'api' as const,
        engineId: a.id,
        model: a.selectedModel || a.defaultModel,
      },
    })),
  ];

  const encodeRef = (r: EngineRef | null) => (r ? `${r.engineType}:${r.engineId}` : '');
  const decodeRef = (val: string): EngineRef | null => {
    if (!val) return null;
    return allEngineOptions.find((o) => o.value === val)?.ref ?? null;
  };

  const apiGroups: { title: string; category: 'cloud' | 'aggregator' | 'local' }[] = [
    { title: 'Cloud', category: 'cloud' },
    { title: 'Aggregators', category: 'aggregator' },
    { title: 'Local', category: 'local' },
  ];

  return (
    <div className="h-full overflow-y-auto space-y-5 pr-2 pb-6">
      <div className="flex items-center justify-between gap-3">
        <div>
          <h2 className="text-xl font-bold tracking-tight">{t('settingsTitle')}</h2>
          <p className="text-xs" style={{ color: 'var(--scrat-text-muted)' }}>
            {t('settingsSubtitle')}
          </p>
        </div>
        <button
          type="button"
          onClick={onBack}
          className="px-3 py-1.5 rounded-xl text-xs font-medium flex items-center gap-1.5 border cursor-pointer hover:bg-black/5 dark:hover:bg-white/5"
          style={{ borderColor: 'var(--scrat-border)' }}
        >
          <ArrowLeft className="w-3.5 h-3.5" />
          {t('back')}
        </button>
      </div>

      {/* Language */}
      <section className="scrat-card rounded-2xl p-5 flex flex-wrap items-center justify-between gap-3">
        <h3 className="text-sm font-semibold">{t('langSection')}</h3>
        <div className="inline-flex rounded-xl p-1 border" style={{ borderColor: 'var(--scrat-border)' }}>
          {(['fr', 'en'] as Language[]).map((lang) => (
            <button
              key={lang}
              type="button"
              onClick={() => onUpdateSettings({ ...settings, language: lang })}
              className={`px-3.5 py-1 rounded-lg text-xs font-medium cursor-pointer ${
                settings.language === lang ? 'text-white' : ''
              }`}
              style={settings.language === lang ? { background: 'var(--scrat-primary)' } : undefined}
            >
              {lang === 'fr' ? 'Français' : 'English'}
            </button>
          ))}
        </div>
      </section>

      {/* Appearance & Color Picker */}
      <section className="scrat-card rounded-2xl p-5 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h3 className="text-sm font-semibold">{t('appearanceSection')}</h3>
          <div className="inline-flex rounded-xl p-1 border" style={{ borderColor: 'var(--scrat-border)' }}>
            {(['dark', 'light', 'system'] as ThemeMode[]).map((m) => (
              <button
                key={m}
                type="button"
                onClick={() => onUpdateSettings({ ...settings, themeMode: m })}
                className={`px-3 py-1 rounded-lg text-xs font-medium cursor-pointer ${
                  settings.themeMode === m ? 'text-white' : ''
                }`}
                style={settings.themeMode === m ? { background: 'var(--scrat-primary)' } : undefined}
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
          onChangePrimary={(primaryColor) => onUpdateSettings({ ...settings, primaryColor })}
          onChangeSecondary={(secondaryColor) => onUpdateSettings({ ...settings, secondaryColor })}
        />
      </section>

      {/* Shortcuts, Capture & Free Format */}
      <section className="scrat-card rounded-2xl p-5 space-y-4">
        <h3 className="text-sm font-semibold">{t('shortcutsSection')}</h3>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
          <div className="space-y-1.5">
            <div className="flex items-center justify-between text-xs">
              <span className="font-medium">{t('longPressLabel')}</span>
              <span className="font-mono font-semibold">{settings.longPressThresholdMs} ms</span>
            </div>
            <input
              type="range"
              min={300}
              max={2000}
              step={50}
              value={settings.longPressThresholdMs}
              onChange={(e) =>
                onUpdateSettings({ ...settings, longPressThresholdMs: Number(e.target.value) })
              }
              className="w-full accent-[var(--scrat-primary)] cursor-pointer"
            />
          </div>

          <div className="space-y-1.5">
            <div className="flex items-center justify-between text-xs">
              <span className="font-medium">{t('pasteDelayLabel')}</span>
              <span className="font-mono font-semibold">{settings.pasteDelayMs} ms</span>
            </div>
            <input
              type="range"
              min={50}
              max={500}
              step={10}
              value={settings.pasteDelayMs}
              onChange={(e) =>
                onUpdateSettings({ ...settings, pasteDelayMs: Number(e.target.value) })
              }
              className="w-full accent-[var(--scrat-primary)] cursor-pointer"
            />
          </div>
        </div>

        <div className="grid grid-cols-1 md:grid-cols-2 gap-4 pt-2 border-t" style={{ borderColor: 'var(--scrat-border)' }}>
          <div className="flex items-center justify-between gap-2">
            <span className="text-xs font-medium">{t('overlayShortcutLabel')}</span>
            <ShortcutRecorder
              value={settings.overlayShortcut}
              language={settings.language}
              onChange={(overlayShortcut) =>
                onUpdateSettings({ ...settings, overlayShortcut })
              }
            />
          </div>

          <div className="space-y-1.5">
            <span className="text-xs font-medium block">{t('outputFormatLabel')}</span>
            <div className="flex flex-wrap items-center gap-1.5">
              <input
                type="text"
                value={settings.outputFormat}
                onChange={(e) =>
                  onUpdateSettings({ ...settings, outputFormat: e.target.value })
                }
                placeholder={t('outputFormatPlaceholder')}
                className="flex-1 min-w-[140px] text-xs px-2.5 py-1.5 rounded-lg border bg-transparent"
                style={{ borderColor: 'var(--scrat-border)' }}
              />
              {FORMAT_SUGGESTIONS.map((fmt) => (
                <button
                  key={fmt}
                  type="button"
                  onClick={() => onUpdateSettings({ ...settings, outputFormat: fmt })}
                  className="px-2 py-1 rounded-md text-[11px] border cursor-pointer hover:bg-black/5 dark:hover:bg-white/5"
                  style={{
                    borderColor:
                      settings.outputFormat.toLowerCase() === fmt.toLowerCase()
                        ? 'var(--scrat-primary)'
                        : 'var(--scrat-border)',
                  }}
                >
                  {fmt}
                </button>
              ))}
            </div>
          </div>
        </div>

        <div className="space-y-2.5 pt-2 border-t" style={{ borderColor: 'var(--scrat-border)' }}>
          <label className="flex items-center justify-between gap-3 text-xs cursor-pointer">
            <span>{t('autoOpenAnnotation')}</span>
            <input
              type="checkbox"
              checked={settings.autoOpenAnnotationEditor}
              onChange={(e) =>
                onUpdateSettings({ ...settings, autoOpenAnnotationEditor: e.target.checked })
              }
              className="accent-[var(--scrat-primary)] cursor-pointer"
            />
          </label>
          <label className="flex items-center justify-between gap-3 text-xs cursor-pointer">
            <span>{t('autoStructurePaste')}</span>
            <input
              type="checkbox"
              checked={settings.autoStructureBeforePaste}
              onChange={(e) =>
                onUpdateSettings({ ...settings, autoStructureBeforePaste: e.target.checked })
              }
              className="accent-[var(--scrat-primary)] cursor-pointer"
            />
          </label>
        </div>
      </section>

      {/* AI Engines */}
      <section className="scrat-card rounded-2xl p-5 space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h3 className="text-sm font-semibold">{t('aiSection')}</h3>
          <div className="inline-flex rounded-xl p-1 border" style={{ borderColor: 'var(--scrat-border)' }}>
            {(['cli', 'api', 'costs', 'routing'] as const).map((tabKey) => (
              <button
                key={tabKey}
                type="button"
                onClick={() => {
                  setAiTab(tabKey);
                  if (tabKey === 'costs') {
                    onRefreshUsage().catch(() => {});
                  }
                }}
                className={`px-3 py-1 rounded-lg text-xs font-medium cursor-pointer ${
                  aiTab === tabKey ? 'text-white' : ''
                }`}
                style={aiTab === tabKey ? { background: 'var(--scrat-primary)' } : undefined}
              >
                {tabKey === 'cli'
                  ? t('cliTab')
                  : tabKey === 'api'
                    ? t('apiTab')
                    : tabKey === 'costs'
                      ? t('costsTab')
                      : t('routingTab')}
              </button>
            ))}
          </div>
        </div>

        {aiTab === 'cli' && (
          <div className="space-y-3">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <span
                className="inline-flex items-center gap-1.5 text-[11px]"
                style={{ color: 'var(--scrat-text-muted)' }}
              >
                <ImageOff className="w-3.5 h-3.5 shrink-0 opacity-75" />
                {t('visionWarningCli')}
              </span>
              <button
                type="button"
                onClick={loadEngines}
                className="px-2.5 py-1 rounded-lg text-xs font-medium flex items-center gap-1.5 border cursor-pointer shrink-0"
                style={{ borderColor: 'var(--scrat-border)' }}
              >
                <RefreshCw className="w-3.5 h-3.5" />
                {t('detectClis')}
              </button>
            </div>

            {settings.cliConfigs.map((cfg) => {
              const st = cliStatuses.find((s) => s.id === cfg.id);
              const testRes = testResults[cfg.id];
              const cliModels = discoveredModels[`cli:${cfg.id}`] ?? [];
              const isActive =
                activeEngine?.engineType === 'cli' && activeEngine.engineId === cfg.id;

              return (
                <div
                  key={cfg.id}
                  className="p-3.5 rounded-xl border space-y-2.5"
                  style={{
                    borderColor: isActive ? 'var(--scrat-primary)' : 'var(--scrat-border)',
                  }}
                >
                  <div className="flex flex-wrap items-center justify-between gap-2">
                    <div className="flex items-center gap-2">
                      <span className="text-xs font-semibold">{cfg.name}</span>
                      <span
                        className="text-[11px] px-2 py-0.5 rounded-md font-medium"
                        style={{
                          background: st?.installed
                            ? 'rgba(var(--scrat-primary-rgb), 0.14)'
                            : 'rgba(120, 120, 120, 0.12)',
                          color: st?.installed ? 'var(--scrat-primary)' : 'var(--scrat-text-muted)',
                        }}
                      >
                        {st?.installed ? t('installed') : t('notFound')}
                      </span>
                    </div>
                    <div className="flex items-center gap-1.5">
                      <button
                        type="button"
                        disabled={busyId === cfg.id}
                        onClick={() => handleDiscoverCliModels(cfg.id)}
                        className="px-2.5 py-1 rounded-lg text-xs font-medium flex items-center gap-1 border cursor-pointer"
                        style={{ borderColor: 'var(--scrat-border)' }}
                      >
                        <Search className="w-3 h-3" />
                        {t('discoverModels')}
                      </button>
                      <button
                        type="button"
                        disabled={busyId === cfg.id}
                        onClick={() => handleTestCli(cfg.id)}
                        className="px-2.5 py-1 rounded-lg text-xs font-medium flex items-center gap-1 border cursor-pointer"
                        style={{ borderColor: 'var(--scrat-border)' }}
                      >
                        <Play className="w-3 h-3" />
                        {t('test')}
                      </button>
                      <button
                        type="button"
                        onClick={() => handleUseCli(cfg.id)}
                        className={`px-3 py-1 rounded-lg text-xs font-semibold flex items-center gap-1 cursor-pointer ${
                          isActive ? 'scrat-primary-btn' : 'border'
                        }`}
                        style={!isActive ? { borderColor: 'var(--scrat-border)' } : undefined}
                      >
                        {isActive && <Check className="w-3 h-3" />}
                        {isActive ? t('activeEngine') : t('useEngine')}
                      </button>
                    </div>
                  </div>

                  <div className="grid grid-cols-1 md:grid-cols-3 gap-2">
                    <input
                      type="text"
                      value={cfg.command}
                      onChange={(e) => {
                        const next = settings.cliConfigs.map((c) =>
                          c.id === cfg.id ? { ...c, command: e.target.value } : c
                        );
                        onUpdateSettings({ ...settings, cliConfigs: next });
                      }}
                      className="px-2.5 py-1.5 rounded-lg text-xs font-mono border bg-transparent"
                      style={{ borderColor: 'var(--scrat-border)' }}
                    />
                    <input
                      type="text"
                      value={cfg.argsTemplate.join(' ')}
                      onChange={(e) => {
                        const args = e.target.value.trim() ? e.target.value.split(/\s+/) : [];
                        const next = settings.cliConfigs.map((c) =>
                          c.id === cfg.id ? { ...c, argsTemplate: args } : c
                        );
                        onUpdateSettings({ ...settings, cliConfigs: next });
                      }}
                      className="px-2.5 py-1.5 rounded-lg text-xs font-mono border bg-transparent"
                      style={{ borderColor: 'var(--scrat-border)' }}
                    />
                    <div className="flex gap-1">
                      {cliModels.length > 0 && (
                        <select
                          value={cfg.selectedModel}
                          onChange={(e) => updateCliModel(cfg.id, e.target.value)}
                          className="max-w-[140px] px-2 py-1.5 rounded-lg text-xs border"
                          style={{ borderColor: 'var(--scrat-border)' }}
                        >
                          <option value="">{t('defaultCliModel')}</option>
                          {cliModels.map((m) => (
                            <option key={m} value={m}>
                              {m}
                            </option>
                          ))}
                        </select>
                      )}
                      <input
                        type="text"
                        value={cfg.selectedModel}
                        onChange={(e) => updateCliModel(cfg.id, e.target.value)}
                        placeholder={t('modelPlaceholder')}
                        className="flex-1 min-w-0 px-2.5 py-1.5 rounded-lg text-xs font-mono border bg-transparent"
                        style={{ borderColor: 'var(--scrat-border)' }}
                      />
                    </div>
                  </div>

                  {testRes && (
                    <p
                      className={`text-[11px] ${testRes.ok ? '' : 'text-red-500'}`}
                      style={testRes.ok ? { color: 'var(--scrat-primary)' } : undefined}
                    >
                      {testRes.message} ({testRes.latencyMs} ms)
                    </p>
                  )}
                </div>
              );
            })}
          </div>
        )}

        {aiTab === 'api' && (
          <div className="space-y-5">
            {apiGroups.map((grp) => (
              <div key={grp.category} className="space-y-2.5">
                <h4
                  className="text-xs font-semibold uppercase tracking-wider"
                  style={{ color: 'var(--scrat-text-muted)' }}
                >
                  {grp.title}
                </h4>
                <div className="space-y-2.5">
                  {settings.apiConfigs
                    .filter((a) => a.category === grp.category)
                    .map((prov) => {
                      const status = apiStatuses.find((s) => s.config.id === prov.id);
                      const models = discoveredModels[prov.id] ?? [];
                      const testRes = testResults[prov.id];
                      const isActive =
                        activeEngine?.engineType === 'api' && activeEngine.engineId === prov.id;

                      return (
                        <div
                          key={prov.id}
                          className="p-3.5 rounded-xl border space-y-2.5"
                          style={{
                            borderColor: isActive ? 'var(--scrat-primary)' : 'var(--scrat-border)',
                          }}
                        >
                          <div className="flex flex-wrap items-center justify-between gap-2">
                            <div className="flex items-center gap-2">
                              <span className="text-xs font-semibold">{prov.name}</span>
                              {(!prov.supportsVision ||
                                isModelNameTextOnly(prov.selectedModel || prov.defaultModel)) && (
                                <span
                                  className="inline-flex items-center gap-1 text-[10px] px-1.5 py-0.5 rounded bg-black/5 dark:bg-white/[0.06] font-medium"
                                  style={{ color: 'var(--scrat-text-muted)' }}
                                >
                                  <ImageOff className="w-3 h-3" />
                                  {t('noImagesBadge')}
                                </span>
                              )}
                              {prov.requiresKey && (
                                <span className="text-[11px]" style={{ color: 'var(--scrat-text-muted)' }}>
                                  {status?.hasKey ? t('keySaved') : t('noKey')}
                                </span>
                              )}
                              {(() => {
                                const provUsage = usage?.byProvider.find(
                                  (u) => u.engineType === 'api' && u.engineId === prov.id
                                );
                                if (!provUsage || provUsage.requests <= 0) return null;
                                return (
                                  <span
                                    className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-black/5 dark:bg-white/[0.06]"
                                    style={{ color: 'var(--scrat-text-muted)' }}
                                  >
                                    {formatUsd(provUsage.totalCostUsd)} · {provUsage.requests} {t('requests')}
                                  </span>
                                );
                              })()}
                            </div>

                            <div className="flex items-center gap-1.5">
                              <button
                                type="button"
                                disabled={busyId === prov.id}
                                onClick={() => handleDiscoverModels(prov.id)}
                                className="px-2.5 py-1 rounded-lg text-xs font-medium flex items-center gap-1 border cursor-pointer"
                                style={{ borderColor: 'var(--scrat-border)' }}
                              >
                                <Search className="w-3 h-3" />
                                {t('discoverModels')}
                              </button>
                              <button
                                type="button"
                                disabled={busyId === prov.id}
                                onClick={() => handleTestApi(prov.id)}
                                className="px-2.5 py-1 rounded-lg text-xs font-medium flex items-center gap-1 border cursor-pointer"
                                style={{ borderColor: 'var(--scrat-border)' }}
                              >
                                <Play className="w-3 h-3" />
                                {t('test')}
                              </button>
                              <button
                                type="button"
                                onClick={() => handleUseApi(prov.id)}
                                className={`px-3 py-1 rounded-lg text-xs font-semibold flex items-center gap-1 cursor-pointer ${
                                  isActive ? 'scrat-primary-btn' : 'border'
                                }`}
                                style={!isActive ? { borderColor: 'var(--scrat-border)' } : undefined}
                              >
                                {isActive && <Check className="w-3 h-3" />}
                                {isActive ? t('activeEngine') : t('useEngine')}
                              </button>
                            </div>
                          </div>

                          <div className="grid grid-cols-1 md:grid-cols-3 gap-2">
                            <input
                              type="url"
                              value={prov.baseUrl}
                              onChange={(e) => {
                                const next = settings.apiConfigs.map((a) =>
                                  a.id === prov.id ? { ...a, baseUrl: e.target.value } : a
                                );
                                onUpdateSettings({ ...settings, apiConfigs: next });
                              }}
                              className="px-2.5 py-1.5 rounded-lg text-xs font-mono border bg-transparent"
                              style={{ borderColor: 'var(--scrat-border)' }}
                            />

                            <div className="flex gap-1">
                              {models.length > 0 && (
                                <select
                                  value={prov.selectedModel}
                                  onChange={(e) => updateApiModel(prov.id, e.target.value)}
                                  className="max-w-[140px] px-2 py-1.5 rounded-lg text-xs border"
                                  style={{ borderColor: 'var(--scrat-border)' }}
                                >
                                  {models.map((m) => (
                                    <option key={m} value={m}>
                                      {m}
                                    </option>
                                  ))}
                                </select>
                              )}
                              <input
                                type="text"
                                value={prov.selectedModel}
                                onChange={(e) => updateApiModel(prov.id, e.target.value)}
                                placeholder={t('modelPlaceholder')}
                                className="flex-1 min-w-0 px-2.5 py-1.5 rounded-lg text-xs font-mono border bg-transparent"
                                style={{ borderColor: 'var(--scrat-border)' }}
                              />
                            </div>

                            <div className="flex items-center gap-1">
                              <input
                                type="password"
                                value={keyDrafts[prov.id] ?? ''}
                                onChange={(e) =>
                                  setKeyDrafts((d) => ({ ...d, [prov.id]: e.target.value }))
                                }
                                onKeyDown={(e) => {
                                  if (e.key === 'Enter') {
                                    e.preventDefault();
                                    handleSaveKey(prov.id);
                                  }
                                }}
                                placeholder={status?.hasKey ? '••••••••' : 'API Key...'}
                                className="flex-1 min-w-0 px-2.5 py-1.5 rounded-lg text-xs font-mono border bg-transparent"
                                style={{ borderColor: 'var(--scrat-border)' }}
                              />
                              <button
                                type="button"
                                disabled={!(keyDrafts[prov.id] ?? '').trim() || busyId === prov.id}
                                onClick={() => handleSaveKey(prov.id)}
                                title={t('saveKeyTooltip')}
                                className={`p-1.5 rounded-lg cursor-pointer transition ${
                                  (keyDrafts[prov.id] ?? '').trim()
                                    ? 'scrat-primary-btn'
                                    : 'border opacity-50 cursor-default'
                                }`}
                                style={
                                  !(keyDrafts[prov.id] ?? '').trim()
                                    ? { borderColor: 'var(--scrat-border)' }
                                    : undefined
                                }
                              >
                                {status?.hasKey && !(keyDrafts[prov.id] ?? '').trim() ? (
                                  <Check className="w-3.5 h-3.5" />
                                ) : (
                                  <KeyRound className="w-3.5 h-3.5" />
                                )}
                              </button>
                              {status?.hasKey && (
                                <button
                                  type="button"
                                  onClick={() => handleDeleteKey(prov.id)}
                                  title={t('deleteKeyTooltip')}
                                  className="p-1.5 rounded-lg border hover:text-red-500 cursor-pointer"
                                  style={{ borderColor: 'var(--scrat-border)' }}
                                >
                                  <Trash2 className="w-3.5 h-3.5" />
                                </button>
                              )}
                            </div>
                          </div>

                          {testRes && (
                            <p
                              className={`text-[11px] ${testRes.ok ? '' : 'text-red-500'}`}
                              style={testRes.ok ? { color: 'var(--scrat-primary)' } : undefined}
                            >
                              {testRes.message}
                            </p>
                          )}
                        </div>
                      );
                    })}
                </div>
              </div>
            ))}
          </div>
        )}

        {aiTab === 'costs' && (
          <div className="space-y-5">
            <div className="grid grid-cols-1 sm:grid-cols-3 gap-3">
              {[
                {
                  label: t('totalCost'),
                  cost: usage?.totalCostUsd ?? 0,
                  requests: usage?.totalRequests ?? 0,
                  tokens: usage?.totalTokens ?? 0,
                },
                {
                  label: t('monthCost'),
                  cost: usage?.monthCostUsd ?? 0,
                  requests: usage?.monthRequests ?? 0,
                  tokens: usage?.monthTokens ?? 0,
                },
                {
                  label: t('todayCost'),
                  cost: usage?.todayCostUsd ?? 0,
                  requests: usage?.todayRequests ?? 0,
                  tokens: usage?.todayTokens ?? 0,
                },
              ].map((card) => (
                <div
                  key={card.label}
                  className="p-3.5 rounded-xl border space-y-1"
                  style={{
                    borderColor: 'var(--scrat-border)',
                    backgroundColor: 'var(--scrat-surface)',
                  }}
                >
                  <p className="text-[11px] font-medium" style={{ color: 'var(--scrat-text-muted)' }}>
                    {card.label}
                  </p>
                  <p className="text-xl font-bold font-mono tracking-tight">
                    {formatUsd(card.cost)}
                  </p>
                  <p className="text-[11px] font-mono" style={{ color: 'var(--scrat-text-muted)' }}>
                    {card.requests} {t('requests')} · {formatCompactTokens(card.tokens)} {t('tokens')}
                  </p>
                </div>
              ))}
            </div>

            {!usage || (usage.byProvider.length === 0 && usage.byModel.length === 0) ? (
              <p className="text-xs py-6 text-center" style={{ color: 'var(--scrat-text-muted)' }}>
                {t('noUsageYet')}
              </p>
            ) : (
              <>
                <div className="space-y-2">
                  <h4
                    className="text-xs font-semibold uppercase tracking-wider"
                    style={{ color: 'var(--scrat-text-muted)' }}
                  >
                    {t('costByApiKey')}
                  </h4>
                  <div className="divide-y rounded-xl border overflow-hidden" style={{ borderColor: 'var(--scrat-border)' }}>
                    {usage.byProvider.map((row) => (
                      <div
                        key={`${row.engineType}:${row.engineId}`}
                        className="px-3.5 py-2.5 flex items-center justify-between gap-3"
                        style={{ borderColor: 'var(--scrat-border)' }}
                      >
                        <div className="min-w-0">
                          <div className="flex items-center gap-2">
                            <span className="text-xs font-semibold truncate">{row.providerName}</span>
                            <span
                              className="text-[10px] font-mono uppercase px-1.5 py-0.5 rounded bg-black/5 dark:bg-white/[0.06]"
                              style={{ color: 'var(--scrat-text-muted)' }}
                            >
                              {row.engineType}
                            </span>
                          </div>
                          <p className="text-[11px] font-mono mt-0.5" style={{ color: 'var(--scrat-text-muted)' }}>
                            {row.requests} {t('requests')} · {formatCompactTokens(row.inputTokens)} /{' '}
                            {formatCompactTokens(row.outputTokens)} {t('inOutTokens')}
                          </p>
                        </div>
                        <div className="text-right shrink-0">
                          <p className="text-xs font-semibold font-mono">{formatUsd(row.totalCostUsd)}</p>
                          <p className="text-[10px] font-mono" style={{ color: 'var(--scrat-text-muted)' }}>
                            {t('monthCost')}: {formatUsd(row.monthCostUsd)}
                          </p>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>

                <div className="space-y-2">
                  <h4
                    className="text-xs font-semibold uppercase tracking-wider"
                    style={{ color: 'var(--scrat-text-muted)' }}
                  >
                    {t('costByModel')}
                  </h4>
                  <div className="divide-y rounded-xl border overflow-hidden" style={{ borderColor: 'var(--scrat-border)' }}>
                    {usage.byModel.map((row) => (
                      <div
                        key={`${row.engineType}:${row.engineId}:${row.model}`}
                        className="px-3.5 py-2.5 flex items-center justify-between gap-3"
                        style={{ borderColor: 'var(--scrat-border)' }}
                      >
                        <div className="min-w-0">
                          <p className="text-xs font-semibold font-mono truncate">
                            {row.model || row.providerName}
                          </p>
                          <p className="text-[11px] font-mono mt-0.5" style={{ color: 'var(--scrat-text-muted)' }}>
                            {row.providerName} · {row.requests} {t('requests')} ·{' '}
                            {formatCompactTokens(row.inputTokens)} / {formatCompactTokens(row.outputTokens)}{' '}
                            {t('inOutTokens')}
                          </p>
                        </div>
                        <div className="text-right shrink-0">
                          <p className="text-xs font-semibold font-mono">{formatUsd(row.totalCostUsd)}</p>
                          <p className="text-[10px] font-mono" style={{ color: 'var(--scrat-text-muted)' }}>
                            {t('monthCost')}: {formatUsd(row.monthCostUsd)}
                          </p>
                        </div>
                      </div>
                    ))}
                  </div>
                </div>
              </>
            )}

            <div
              className="flex flex-wrap items-center justify-between gap-3 pt-2 border-t"
              style={{ borderColor: 'var(--scrat-border)' }}
            >
              <p className="text-[11px] max-w-xl" style={{ color: 'var(--scrat-text-muted)' }}>
                {t('costsDisclaimer')}
              </p>
              <button
                type="button"
                disabled={!usage || usage.totalRequests === 0}
                onClick={async () => {
                  if (!isTauriRuntime()) return;
                  await api.resetUsageStats();
                  await onRefreshUsage();
                }}
                className="px-3 py-1.5 rounded-lg text-xs font-medium border cursor-pointer disabled:opacity-40 hover:bg-black/5 dark:hover:bg-white/5 shrink-0"
                style={{ borderColor: 'var(--scrat-border)' }}
              >
                {t('resetCosts')}
              </button>
            </div>
          </div>
        )}

        {aiTab === 'routing' && (
          <div className="space-y-4">
            <div className="space-y-1">
              <label className="text-xs font-medium">{t('fallbackLabel')}</label>
              <select
                value={encodeRef(settings.fallbackEngine)}
                onChange={(e) =>
                  onUpdateSettings({
                    ...settings,
                    fallbackEngine: decodeRef(e.target.value),
                  })
                }
                className="w-full px-2.5 py-2 rounded-xl text-xs border"
                style={{ borderColor: 'var(--scrat-border)' }}
              >
                <option value="">{t('noFallback')}</option>
                {allEngineOptions.map((opt) => (
                  <option key={opt.value} value={opt.value}>
                    {opt.label}
                  </option>
                ))}
              </select>
            </div>

            <div className="space-y-1.5">
              <div className="flex items-center justify-between gap-2">
                <label className="text-xs font-medium">{t('systemPromptLabel')}</label>
                <button
                  type="button"
                  onClick={async () => {
                    if (isTauriRuntime()) {
                      const def = await api.getDefaultStructuringPrompt();
                      onUpdateSettings({ ...settings, structuringSystemPrompt: def });
                    }
                  }}
                  className="text-[11px] hover:underline cursor-pointer"
                  style={{ color: 'var(--scrat-text-muted)' }}
                >
                  {t('resetDefaultPrompt')}
                </button>
              </div>
              <textarea
                rows={7}
                value={settings.structuringSystemPrompt}
                onChange={(e) =>
                  onUpdateSettings({ ...settings, structuringSystemPrompt: e.target.value })
                }
                className="w-full p-3 rounded-xl text-xs font-mono border bg-transparent resize-y"
                style={{ borderColor: 'var(--scrat-border)' }}
              />
            </div>

            <div className="flex items-center justify-between gap-4 pt-2 border-t" style={{ borderColor: 'var(--scrat-border)' }}>
              <span className="text-xs font-medium">{t('monthlyQuotaLabel')}</span>
              <input
                type="number"
                min={0}
                step={10000}
                value={settings.monthlyTokenQuota}
                onChange={(e) =>
                  onUpdateSettings({
                    ...settings,
                    monthlyTokenQuota: Math.max(0, Number(e.target.value) || 0),
                  })
                }
                className="w-36 px-3 py-1.5 rounded-lg text-xs font-mono border bg-transparent text-right"
                style={{ borderColor: 'var(--scrat-border)' }}
              />
            </div>

            <div className="pt-2 border-t" style={{ borderColor: 'var(--scrat-border)' }}>
              <button
                type="button"
                onClick={() => onUpdateSettings({ ...settings, onboardingCompleted: false })}
                className="px-3 py-1.5 rounded-xl text-xs font-medium flex items-center gap-1.5 border cursor-pointer hover:bg-black/5 dark:hover:bg-white/5"
                style={{ borderColor: 'var(--scrat-border)' }}
              >
                <Sparkles className="w-3.5 h-3.5" />
                {t('reopenOnboarding')}
              </button>
            </div>
          </div>
        )}
      </section>
    </div>
  );
};
