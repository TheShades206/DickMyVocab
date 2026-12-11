import { invoke } from "@tauri-apps/api/core";
import type {
  AppSettings,
  BookmarkItem,
  BootstrapStatus,
  ContextComparisonItem,
  ContextMode,
  DictionaryStats,
  DirectionMode,
  EntryDetail,
  HistoryItem,
  OnlineEnrichment,
  SearchResponse,
  TranslateResult,
  UpdateInfo,
} from "../types/dictionary";

export const api = {
  getBootstrapStatus: () => invoke<BootstrapStatus>("get_bootstrap_status"),
  getDictionaryStats: () => invoke<DictionaryStats>("get_dictionary_stats"),

  searchDictionary: (
    query: string,
    directionMode: DirectionMode,
    domainFilter?: string,
    limit = 28
  ) =>
    invoke<SearchResponse>("search_dictionary", {
      query,
      directionMode,
      domainFilter: domainFilter ?? null,
      limit,
    }),

  getEntryDetail: (entryId: number) =>
    invoke<EntryDetail>("get_entry_detail", { entryId }),

  enrichEntry: (word: string, direction: string) =>
    invoke<OnlineEnrichment>("enrich_entry", { word, direction }),

  translateContext: (
    sourceText: string,
    directionMode: DirectionMode,
    contextMode: ContextMode
  ) =>
    invoke<TranslateResult>("translate_context", {
      sourceText,
      directionMode,
      contextMode,
    }),

  compareContexts: (sourceText: string, directionMode: DirectionMode) =>
    invoke<ContextComparisonItem[]>("compare_contexts", {
      sourceText,
      directionMode,
    }),

  getHistory: (limit = 40) => invoke<HistoryItem[]>("get_history", { limit }),
  addHistory: (word: string, direction: string, entryId: number | null) =>
    invoke<void>("add_history", { word, direction, entryId }),
  clearHistory: () => invoke<void>("clear_history"),

  getBookmarks: () => invoke<BookmarkItem[]>("get_bookmarks"),
  toggleBookmark: (
    entryId: number | null,
    word: string,
    direction: string,
    ipa: string,
    preview: string
  ) =>
    invoke<boolean>("toggle_bookmark", {
      entryId,
      word,
      direction,
      ipa,
      preview,
    }),
  updateBookmarkNote: (word: string, direction: string, note: string) =>
    invoke<void>("update_bookmark_note", { word, direction, note }),
  exportBookmarks: (format: "csv" | "json") =>
    invoke<string>("export_bookmarks", { format }),

  getSettings: () => invoke<AppSettings>("get_settings"),
  saveSettings: (settings: AppSettings) =>
    invoke<void>("save_settings", { settings }),

  fetchPronunciationAudio: (audioUrl: string) =>
    invoke<string>("fetch_pronunciation_audio", { audioUrl }),

  hideQuickPopup: () => invoke<void>("hide_quick_popup"),
  openMainWithWord: (word: string) =>
    invoke<void>("open_main_with_word", { word }),

  checkForUpdates: () => invoke<UpdateInfo>("check_for_updates"),
  downloadAndInstallUpdate: (downloadUrl: string, assetName: string) =>
    invoke<void>("download_and_install_update", { downloadUrl, assetName }),
  setWindowThemeIcon: (theme: "light" | "dark") =>
    invoke<void>("set_window_theme_icon", { theme }),
};

/** Đọc phát âm bằng Web Speech API trên Windows WebView2 (hỗ trợ cả en-US, en-GB và vi-VN offline). */
export function speakViaWebSpeech(text: string, lang: "en-US" | "en-GB" | "vi-VN") {
  if (!("speechSynthesis" in window) || !text.trim()) return;
  window.speechSynthesis.cancel();
  const utter = new SpeechSynthesisUtterance(text);
  utter.lang = lang;
  utter.rate = 0.96;
  const voices = window.speechSynthesis.getVoices();
  const matched = voices.find((v) =>
    v.lang.toLowerCase().startsWith(lang.toLowerCase().slice(0, 2))
  );
  if (matched) utter.voice = matched;
  window.speechSynthesis.speak(utter);
}
