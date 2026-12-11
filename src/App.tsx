import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { BootstrapOverlay } from "./components/BootstrapOverlay";
import { ChangelogModal } from "./components/ChangelogModal";
import { ContextTranslatorView } from "./components/ContextTranslatorView";
import { DictionaryView } from "./components/DictionaryView";
import { SettingsView } from "./components/SettingsView";
import { ThumbIndexSpine } from "./components/ThumbIndexSpine";
import { UpdateBanner } from "./components/UpdateBanner";
import { VocabularyNotebookView } from "./components/VocabularyNotebookView";
import { APP_VERSION } from "./data/changelog";
import { api } from "./lib/api";
import type {
  AppSettings,
  BootstrapStatus,
  DictionaryStats,
  NavTab,
  UpdateDownloadProgress,
  UpdateInfo,
} from "./types/dictionary";

const DEFAULT_SETTINGS: AppSettings = {
  theme: "light",
  font_size: "medium",
  online_enrichment: true,
  quick_shortcut: "CommandOrControl+Shift+D",
  default_context: "auto",
  auto_check_updates: true,
  offline_mode: false,
  ui_scale: 100,
  sidebar_expanded: false,
  show_changelog_on_launch: true,
  last_seen_changelog_version: "",
};

export function App() {
  const [bootstrap, setBootstrap] = useState<BootstrapStatus>({
    ready: false,
    extracting: true,
    percent: 0,
    message: "Đang kiểm tra kho từ điển...",
  });
  const [stats, setStats] = useState<DictionaryStats | null>(null);
  const [settings, setSettings] = useState<AppSettings>(DEFAULT_SETTINGS);
  const [activeTab, setActiveTab] = useState<NavTab>("dictionary");
  const [externalWordTrigger, setExternalWordTrigger] = useState<string | null>(
    null
  );

  const [changelogOpen, setChangelogOpen] = useState(false);
  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);
  const [bannerDismissed, setBannerDismissed] = useState(false);
  const [updateProgress, setUpdateProgress] =
    useState<UpdateDownloadProgress | null>(null);
  const [downloadingUpdate, setDownloadingUpdate] = useState(false);

  const autoCheckedRef = useRef(false);
  const settingsRef = useRef<AppSettings>(DEFAULT_SETTINGS);

  useEffect(() => {
    settingsRef.current = settings;
    document.documentElement.setAttribute("data-theme", settings.theme);
    const clampedScale = Math.min(130, Math.max(85, settings.ui_scale || 100));
    document.documentElement.style.zoom = `${clampedScale}%`;
    api.setWindowThemeIcon(settings.theme).catch(() => {});
  }, [settings]);

  const handleUpdateSettings = useCallback(async (next: AppSettings) => {
    setSettings(next);
    await api.saveSettings(next).catch(() => {});
  }, []);

  const handleCheckUpdates = useCallback(async () => {
    const info = await api.checkForUpdates();
    setUpdateInfo(info);
    if (info.has_update) {
      setBannerDismissed(false);
    }
    return info;
  }, []);

  const handleInstallUpdate = useCallback(async (info: UpdateInfo) => {
    if (!info.download_url) return;
    setDownloadingUpdate(true);
    try {
      await api.downloadAndInstallUpdate(
        info.download_url,
        info.asset_name ?? "DickMyVocab-setup.exe"
      );
    } catch {
      setDownloadingUpdate(false);
    }
  }, []);

  useEffect(() => {
    api
      .getSettings()
      .then((s) => {
        const merged: AppSettings = { ...DEFAULT_SETTINGS, ...s };
        setSettings(merged);
        if (
          merged.show_changelog_on_launch ||
          merged.last_seen_changelog_version !== APP_VERSION
        ) {
          setChangelogOpen(true);
        }
        if (
          !merged.offline_mode &&
          merged.auto_check_updates &&
          !autoCheckedRef.current
        ) {
          autoCheckedRef.current = true;
          window.setTimeout(() => {
            handleCheckUpdates().catch(() => {});
          }, 1500);
        }
      })
      .catch(() => {
        setChangelogOpen(true);
      });

    let pollTimer: number | undefined;
    const fetchInitial = async () => {
      try {
        const st = await api.getBootstrapStatus();
        setBootstrap(st);
        if (st.ready) {
          const statsData = await api.getDictionaryStats();
          setStats(statsData);
        } else {
          pollTimer = window.setInterval(async () => {
            const cur = await api.getBootstrapStatus();
            setBootstrap(cur);
            if (cur.ready) {
              window.clearInterval(pollTimer);
              const statsData = await api.getDictionaryStats();
              setStats(statsData);
            }
          }, 350);
        }
      } catch {
        // Bỏ qua khi chạy ngoài Tauri runtime
      }
    };
    fetchInitial();

    const unlistenProgress = listen<BootstrapStatus>(
      "dict-extract-progress",
      async (ev) => {
        setBootstrap(ev.payload);
        if (ev.payload.ready) {
          const statsData = await api.getDictionaryStats().catch(() => null);
          if (statsData) setStats(statsData);
        }
      }
    );

    const unlistenUpdate = listen<UpdateDownloadProgress>(
      "update-download-progress",
      (ev) => {
        setUpdateProgress(ev.payload);
        if (ev.payload.error) {
          setDownloadingUpdate(false);
        }
      }
    );

    const unlistenOpenWord = listen<string>("open-lookup-word", (ev) => {
      if (ev.payload) {
        setActiveTab("dictionary");
        setExternalWordTrigger(ev.payload);
      }
    });

    // Phím tắt Alt+1..4 và Ctrl+= / Ctrl+- / Ctrl+0
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.altKey) {
        if (e.key === "1") setActiveTab("dictionary");
        else if (e.key === "2") setActiveTab("translate");
        else if (e.key === "3") setActiveTab("notebook");
        else if (e.key === "4") setActiveTab("settings");
      } else if (e.ctrlKey || e.metaKey) {
        const cur = settingsRef.current;
        if (e.key === "=" || e.key === "+") {
          e.preventDefault();
          const next = Math.min(130, cur.ui_scale + 5);
          handleUpdateSettings({ ...cur, ui_scale: next });
        } else if (e.key === "-") {
          e.preventDefault();
          const next = Math.max(85, cur.ui_scale - 5);
          handleUpdateSettings({ ...cur, ui_scale: next });
        } else if (e.key === "0") {
          e.preventDefault();
          handleUpdateSettings({ ...cur, ui_scale: 100 });
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);

    return () => {
      if (pollTimer) window.clearInterval(pollTimer);
      window.removeEventListener("keydown", onKeyDown);
      unlistenProgress.then((fn) => fn());
      unlistenUpdate.then((fn) => fn());
      unlistenOpenWord.then((fn) => fn());
    };
  }, [handleCheckUpdates, handleUpdateSettings]);

  const handleToggleTheme = () => {
    const nextTheme = settings.theme === "light" ? "dark" : "light";
    handleUpdateSettings({ ...settings, theme: nextTheme });
  };

  const handleToggleSidebar = () => {
    handleUpdateSettings({
      ...settings,
      sidebar_expanded: !settings.sidebar_expanded,
    });
  };

  const handleToggleOffline = () => {
    const nextOffline = !settings.offline_mode;
    handleUpdateSettings({ ...settings, offline_mode: nextOffline });
    if (!nextOffline && settings.auto_check_updates && !autoCheckedRef.current) {
      autoCheckedRef.current = true;
      handleCheckUpdates().catch(() => {});
    }
  };

  const handleCloseChangelog = () => {
    setChangelogOpen(false);
    if (settings.last_seen_changelog_version !== APP_VERSION) {
      handleUpdateSettings({
        ...settings,
        last_seen_changelog_version: APP_VERSION,
      });
    }
  };

  const handleHideChangelogUntilNext = () => {
    setChangelogOpen(false);
    handleUpdateSettings({
      ...settings,
      show_changelog_on_launch: false,
      last_seen_changelog_version: APP_VERSION,
    });
  };

  const handleJumpToDictionary = useCallback((word: string) => {
    setActiveTab("dictionary");
    setExternalWordTrigger(word);
  }, []);

  const handleConsumeExternalWord = useCallback(() => {
    setExternalWordTrigger(null);
  }, []);

  return (
    <div className="flex h-full w-full overflow-hidden bg-canvas text-ink-primary">
      <BootstrapOverlay status={bootstrap} theme={settings.theme} />

      <ChangelogModal
        open={bootstrap.ready && changelogOpen}
        theme={settings.theme}
        onClose={handleCloseChangelog}
        onHideUntilNextVersion={handleHideChangelogUntilNext}
      />

      <ThumbIndexSpine
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        theme={settings.theme}
        onToggleTheme={handleToggleTheme}
        expanded={settings.sidebar_expanded}
        onToggleExpanded={handleToggleSidebar}
        offlineMode={settings.offline_mode}
        onToggleOffline={handleToggleOffline}
      />

      <div className="flex min-w-0 flex-1 flex-col overflow-hidden">
        {!settings.offline_mode &&
          updateInfo &&
          updateInfo.has_update &&
          !bannerDismissed && (
            <UpdateBanner
              updateInfo={updateInfo}
              progress={updateProgress}
              downloading={downloadingUpdate}
              onInstall={() => handleInstallUpdate(updateInfo)}
              onDismiss={() => setBannerDismissed(true)}
            />
          )}

        <div className="min-h-0 flex-1 overflow-hidden">
          {activeTab === "dictionary" && (
            <DictionaryView
              stats={stats}
              fontSize={settings.font_size}
              onlineEnrichment={settings.online_enrichment}
              offlineMode={settings.offline_mode}
              externalWordTrigger={externalWordTrigger}
              onConsumeExternalWord={handleConsumeExternalWord}
            />
          )}
          {activeTab === "translate" && (
            <ContextTranslatorView
              defaultContext={settings.default_context}
              fontSize={settings.font_size}
              offlineMode={settings.offline_mode}
              onJumpToDictionary={handleJumpToDictionary}
            />
          )}
          {activeTab === "notebook" && (
            <VocabularyNotebookView onOpenWord={handleJumpToDictionary} />
          )}
          {activeTab === "settings" && (
            <SettingsView
              settings={settings}
              stats={stats}
              updateInfo={updateInfo}
              updateProgress={updateProgress}
              downloadingUpdate={downloadingUpdate}
              onUpdateSettings={handleUpdateSettings}
              onCheckUpdates={handleCheckUpdates}
              onInstallUpdate={handleInstallUpdate}
              onOpenChangelog={() => setChangelogOpen(true)}
            />
          )}
        </div>
      </div>
    </div>
  );
}

export default App;
