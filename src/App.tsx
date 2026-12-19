import React, { useEffect, useRef, useState } from 'react';
import { RegionCaptureOverlay } from './components/capture/RegionCaptureOverlay';
import { ToastView } from './components/common/ToastView';
import { ContextWorkspace } from './components/main/ContextWorkspace';
import { SettingsPage } from './components/main/SettingsPage';
import { Sidebar } from './components/main/Sidebar';
import { OnboardingWizard } from './components/onboarding/OnboardingWizard';
import { QuickOverlay } from './components/overlay/QuickOverlay';
import { DEFAULT_LONG_PRESS_MS, DEFAULT_PASTE_DELAY_MS } from './constants/app';
import { DEFAULT_API_PROVIDERS, DEFAULT_CLI_ENGINES } from './constants/providers';
import { applyTheme, DEFAULT_THEME_CONFIG } from './constants/theme';
import { api, isTauriRuntime, safeListen } from './lib/tauri';
import type { AppSettings, BasketWithItems, UsageSummary } from './types';

function createFallbackSettings(): AppSettings {
  return {
    language: 'fr',
    onboardingCompleted: false,
    themeMode: DEFAULT_THEME_CONFIG.themeMode,
    primaryColor: DEFAULT_THEME_CONFIG.primaryColor,
    secondaryColor: DEFAULT_THEME_CONFIG.secondaryColor,
    longPressThresholdMs: DEFAULT_LONG_PRESS_MS,
    pasteDelayMs: DEFAULT_PASTE_DELAY_MS,
    overlayShortcut: 'Alt+Space',
    includeScreenshots: true,
    autoOpenAnnotationEditor: false,
    autoStructureBeforePaste: false,
    outputFormat: 'Markdown',
    structuringSystemPrompt: '',
    primaryEngine: null,
    structuringEngine: null,
    fallbackEngine: null,
    monthlyTokenQuota: 0,
    cliConfigs: DEFAULT_CLI_ENGINES,
    apiConfigs: DEFAULT_API_PROVIDERS,
  };
}

export const App: React.FC = () => {
  const windowType = new URLSearchParams(window.location.search).get('window') || 'main';
  const [settings, setSettings] = useState<AppSettings>(createFallbackSettings);
  const [settingsLoaded, setSettingsLoaded] = useState(!isTauriRuntime());
  const [view, setView] = useState<'workspace' | 'settings'>('workspace');
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [history, setHistory] = useState<BasketWithItems[]>([]);
  const [usage, setUsage] = useState<UsageSummary | null>(null);
  const [isDark, setIsDark] = useState(true);
  const longPressMsRef = useRef(settings.longPressThresholdMs);

  useEffect(() => {
    longPressMsRef.current = settings.longPressThresholdMs;
  }, [settings.longPressThresholdMs]);

  useEffect(() => {
    let captureTimer: number | null = null;
    const clearCaptureTimer = () => {
      if (captureTimer !== null) {
        window.clearTimeout(captureTimer);
        captureTimer = null;
      }
    };

    const onKeyDown = (e: KeyboardEvent) => {
      const k = e.key.toLowerCase();
      if (
        e.key === 'F12' ||
        ((e.ctrlKey || e.metaKey) && e.shiftKey && ['c', 'i', 'j'].includes(k))
      ) {
        e.preventDefault();
        e.stopPropagation();

        // In-app fallback so Ctrl+Shift+C long-press works even when Scrat is focused
        if (
          isTauriRuntime() &&
          windowType !== 'capture' &&
          (e.ctrlKey || e.metaKey) &&
          e.shiftKey &&
          k === 'c' &&
          !e.repeat &&
          captureTimer === null
        ) {
          const threshold = Math.max(300, Math.min(2000, longPressMsRef.current || 1000));
          captureTimer = window.setTimeout(() => {
            captureTimer = null;
            api.triggerScreenCapture().catch(() => {});
          }, threshold);
        }
      }
    };
    const onKeyUp = (e: KeyboardEvent) => {
      const k = e.key.toLowerCase();
      if (k === 'c' || e.key === 'Control' || e.key === 'Shift' || e.key === 'Meta') {
        clearCaptureTimer();
      }
    };
    const onContextMenu = (e: MouseEvent) => {
      const target = e.target as HTMLElement | null;
      const isEditable =
        target instanceof HTMLInputElement ||
        target instanceof HTMLTextAreaElement ||
        target?.isContentEditable;
      if (!isEditable) {
        e.preventDefault();
      }
    };
    window.addEventListener('keydown', onKeyDown, true);
    window.addEventListener('keyup', onKeyUp, true);
    window.addEventListener('blur', clearCaptureTimer);
    window.addEventListener('contextmenu', onContextMenu, true);
    return () => {
      clearCaptureTimer();
      window.removeEventListener('keydown', onKeyDown, true);
      window.removeEventListener('keyup', onKeyUp, true);
      window.removeEventListener('blur', clearCaptureTimer);
      window.removeEventListener('contextmenu', onContextMenu, true);
    };
  }, [windowType]);

  useEffect(() => {
    const res = applyTheme(settings.themeMode, settings.primaryColor, settings.secondaryColor);
    setIsDark(res.isDark);
  }, [settings.themeMode, settings.primaryColor, settings.secondaryColor]);

  const refreshSidebarData = async () => {
    if (!isTauriRuntime()) return;
    try {
      const [h, u] = await Promise.all([api.listSavedBaskets(), api.getUsageSummary()]);
      setHistory(h);
      setUsage(u);
    } catch {
      // ignore
    }
  };

  useEffect(() => {
    if (!isTauriRuntime()) return;

    api
      .getSettings()
      .then((s) => {
        setSettings(s);
        setSettingsLoaded(true);
      })
      .catch(() => setSettingsLoaded(true));

    refreshSidebarData();

    const unlisteners: Array<() => void> = [];
    safeListen<AppSettings>('settings-updated', (s) => setSettings(s)).then((u) =>
      unlisteners.push(u)
    );
    safeListen('ai-stream-event', () => refreshSidebarData()).then((u) =>
      unlisteners.push(u)
    );
    safeListen('basket-updated', () => refreshSidebarData()).then((u) =>
      unlisteners.push(u)
    );

    return () => {
      unlisteners.forEach((u) => u());
    };
  }, []);

  const handleUpdateSettings = async (next: AppSettings) => {
    setSettings(next);
    if (isTauriRuntime()) {
      await api.saveSettings(next);
    }
  };

  const handleNewChat = async () => {
    if (isTauriRuntime()) {
      await api.startNewChat();
      await refreshSidebarData();
    }
    setView('workspace');
  };

  const handleRestoreHistory = async (id: string) => {
    if (isTauriRuntime()) {
      await api.restoreSavedBasket(id);
    }
    setView('workspace');
  };

  const handleRenameHistory = async (id: string, title: string) => {
    const trimmed = title.trim();
    if (!trimmed) return;
    setHistory((prev) =>
      prev.map((e) =>
        e.basket.id === id ? { ...e, basket: { ...e.basket, title: trimmed } } : e
      )
    );
    if (isTauriRuntime()) {
      await api.renameSavedBasket(id, trimmed);
      await refreshSidebarData();
    }
  };

  const handleDeleteHistory = async (id: string) => {
    setHistory((prev) => prev.filter((e) => e.basket.id !== id));
    if (isTauriRuntime()) {
      await api.deleteSavedBasket(id);
      await refreshSidebarData();
    }
  };

  if (windowType === 'capture') {
    return <RegionCaptureOverlay language={settings.language} />;
  }

  if (windowType === 'toast') {
    return <ToastView />;
  }

  if (windowType === 'overlay') {
    return (
      <QuickOverlay
        settings={settings}
        onUpdateSettings={handleUpdateSettings}
      />
    );
  }

  if (!settingsLoaded) {
    return <div className="h-screen w-screen scrat-gradient-bg" />;
  }

  if (!settings.onboardingCompleted) {
    return (
      <OnboardingWizard
        settings={settings}
        isDark={isDark}
        onUpdateSettings={handleUpdateSettings}
      />
    );
  }

  return (
    <div className="h-screen w-screen scrat-gradient-bg flex overflow-hidden">
      <Sidebar
        collapsed={sidebarCollapsed}
        onToggleCollapse={() => setSidebarCollapsed(true)}
        language={settings.language}
        settings={settings}
        history={history}
        usage={usage}
        isDark={isDark}
        inSettings={view === 'settings'}
        onNewChat={handleNewChat}
        onRestoreHistory={handleRestoreHistory}
        onRenameHistory={handleRenameHistory}
        onDeleteHistory={handleDeleteHistory}
        onToggleDark={() =>
          handleUpdateSettings({
            ...settings,
            themeMode: isDark ? 'light' : 'dark',
          })
        }
        onOpenSettings={() => setView((v) => (v === 'settings' ? 'workspace' : 'settings'))}
        onUpdateSettings={handleUpdateSettings}
      />
      <main className="flex-1 min-w-0 h-full overflow-hidden">
        {view === 'settings' ? (
          <div className="h-full p-6 overflow-hidden">
            <SettingsPage
              settings={settings}
              usage={usage}
              isDark={isDark}
              onUpdateSettings={handleUpdateSettings}
              onRefreshUsage={refreshSidebarData}
              onBack={() => setView('workspace')}
            />
          </div>
        ) : (
          <ContextWorkspace
            settings={settings}
            language={settings.language}
            sidebarCollapsed={sidebarCollapsed}
            onExpandSidebar={() => setSidebarCollapsed(false)}
            onUpdateSettings={handleUpdateSettings}
            onOpenSettings={() => setView('settings')}
          />
        )}
      </main>
    </div>
  );
};

export default App;
