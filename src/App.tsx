import { listen } from "@tauri-apps/api/event";
import { useCallback, useEffect, useRef, useState } from "react";
import { BootstrapOverlay } from "./components/BootstrapOverlay";
import { ContextTranslatorView } from "./components/ContextTranslatorView";
import { DictionaryView } from "./components/DictionaryView";
import { SettingsView } from "./components/SettingsView";
import { ThumbIndexSpine } from "./components/ThumbIndexSpine";
import { UpdateBanner } from "./components/UpdateBanner";
import { VocabularyNotebookView } from "./components/VocabularyNotebookView";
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

  const [updateInfo, setUpdateInfo] = useState<UpdateInfo | null>(null);
  const [bannerDismissed, setBannerDismissed] = useState(false);
  const [updateProgress, setUpdateProgress] =
    useState<UpdateDownloadProgress | null>(null);
  const [downloadingUpdate, setDownloadingUpdate] = useState(false);
  const autoCheckedRef = useRef(false);

  // Áp dụng theme Paper & Ink vào thẻ <html>
  useEffect(() => {
    document.documentElement.setAttribute("data-theme", settings.theme);
  }, [settings.theme]);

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
    let loadedSettings = DEFAULT_SETTINGS;
    api
      .getSettings()
      .then((s) => {
        loadedSettings = s;
        setSettings(s);
      })
      .catch(() => {});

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

    // Phím tắt Alt+1..4 để chuyển tab nhanh
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.altKey) {
        if (e.key === "1") setActiveTab("dictionary");
        else if (e.key === "2") setActiveTab("translate");
        else if (e.key === "3") setActiveTab("notebook");
        else if (e.key === "4") setActiveTab("settings");
      }
    };
    window.addEventListener("keydown", onKeyDown);

    // Tự động kiểm tra bản mới âm thầm sau khi mở ứng dụng
    const autoCheckTimer = window.setTimeout(() => {
      if (loadedSettings.auto_check_updates && !autoCheckedRef.current) {
        autoCheckedRef.current = true;
        handleCheckUpdates().catch(() => {});
      }
    }, 1800);

    return () => {
      if (pollTimer) window.clearInterval(pollTimer);
      window.clearTimeout(autoCheckTimer);
      window.removeEventListener("keydown", onKeyDown);
      unlistenProgress.then((fn) => fn());
      unlistenUpdate.then((fn) => fn());
      unlistenOpenWord.then((fn) => fn());
    };
  }, [handleCheckUpdates]);

  const handleUpdateSettings = async (next: AppSettings) => {
    setSettings(next);
    await api.saveSettings(next);
  };

  const handleToggleTheme = () => {
    const nextTheme = settings.theme === "light" ? "dark" : "light";
    handleUpdateSettings({ ...settings, theme: nextTheme });
  };

  const handleJumpToDictionary = useCallback((word: string) => {
    setActiveTab("dictionary");
    setExternalWordTrigger(word);
  }, []);

  const handleConsumeExternalWord = useCallback(() => {
    setExternalWordTrigger(null);
  }, []);

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-canvas text-ink-primary">
      <BootstrapOverlay status={bootstrap} />

      <ThumbIndexSpine
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        theme={settings.theme}
        onToggleTheme={handleToggleTheme}
      />

      <div className="flex min-w-0 flex-1 flex-col overflow-hidden">
        {updateInfo && updateInfo.has_update && !bannerDismissed && (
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
              externalWordTrigger={externalWordTrigger}
              onConsumeExternalWord={handleConsumeExternalWord}
            />
          )}
          {activeTab === "translate" && (
            <ContextTranslatorView
              defaultContext={settings.default_context}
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
            />
          )}
        </div>
      </div>
    </div>
  );
}

export default App;
