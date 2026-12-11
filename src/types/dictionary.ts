export type Direction = "en_vi" | "vi_en";
export type DirectionMode = "auto" | "en_vi" | "vi_en";
export type ContextMode = "auto" | "casual" | "business" | "tech" | "academic" | "finance";
export type NavTab = "dictionary" | "translate" | "notebook" | "settings";

export interface BootstrapStatus {
  ready: boolean;
  extracting: boolean;
  percent: number;
  message: string;
}

export interface DictionaryStats {
  entry_count: number;
  en_vi_count: number;
  vi_en_count: number;
  sense_count: number;
  example_count: number;
  domain_term_count: number;
  sources: string[];
  profile: string;
  version: string;
}

export interface SearchHit {
  id: number;
  word: string;
  direction: Direction;
  ipa: string;
  preview: string;
  sources: string[];
  domains: string[];
  match_kind: string;
}

export interface SearchResponse {
  detected_direction: Direction;
  hits: SearchHit[];
}

export interface SenseItem {
  id: number;
  pos: string;
  domain: string;
  definition: string;
  source: string;
}

export interface ExampleItem {
  id: number;
  source_text: string;
  target_text: string;
  direction: Direction;
  domain: string;
  source: string;
}

export interface ContextNuanceItem {
  domain: string;
  target_term: string;
  note: string;
}

export interface EntryDetail {
  id: number;
  word: string;
  direction: Direction;
  ipa_uk: string;
  ipa_us: string;
  ipa_vi: string;
  sources: string[];
  domains: string[];
  synonyms: string[];
  antonyms: string[];
  senses: SenseItem[];
  examples: ExampleItem[];
  context_nuances: ContextNuanceItem[];
  is_bookmarked: boolean;
}

export interface OnlineEnrichment {
  ipa_uk: string | null;
  ipa_us: string | null;
  audio_uk_url: string | null;
  audio_us_url: string | null;
  extra_synonyms: string[];
  extra_antonyms: string[];
  extra_english_defs: string[];
}

export interface ContextAdjustment {
  source_term: string;
  chosen_translation: string;
  domain: string;
  reason: string;
}

export interface TermDomainMeaning {
  domain: string;
  meaning: string;
  note: string;
}

export interface SensitiveTerm {
  term: string;
  start_char: number;
  end_char: number;
  active_domain: string;
  active_meaning: string;
  other_meanings: TermDomainMeaning[];
}

export interface TranslateResult {
  source_text: string;
  translated_text: string;
  direction: Direction;
  requested_context: ContextMode;
  resolved_context: ContextMode;
  engine_used: string;
  is_offline: boolean;
  from_cache: boolean;
  adjustments: ContextAdjustment[];
  sensitive_terms: SensitiveTerm[];
  register_notes: string[];
}

export interface ContextComparisonItem {
  context: ContextMode;
  context_label: string;
  translated_text: string;
  adjustments: ContextAdjustment[];
}

export interface HistoryItem {
  id: number;
  word: string;
  direction: Direction;
  entry_id: number | null;
  created_at: string;
}

export interface BookmarkItem {
  id: number;
  entry_id: number | null;
  word: string;
  direction: Direction;
  ipa: string;
  preview: string;
  note: string;
  created_at: string;
}

export type FontSizeOption = "small" | "medium" | "large" | "xlarge";

export interface AppSettings {
  theme: "light" | "dark";
  font_size: FontSizeOption;
  online_enrichment: boolean;
  quick_shortcut: string;
  default_context: ContextMode;
  auto_check_updates: boolean;
  offline_mode: boolean;
  ui_scale: number;
  sidebar_expanded: boolean;
  show_changelog_on_launch: boolean;
  last_seen_changelog_version: string;
}

export interface UpdateInfo {
  current_version: string;
  latest_version: string;
  has_update: boolean;
  release_name: string;
  release_notes: string;
  published_at: string;
  html_url: string;
  download_url: string | null;
  asset_name: string | null;
  asset_size: number;
}

export interface UpdateDownloadProgress {
  percent: number;
  downloaded_bytes: number;
  total_bytes: number;
  status: string;
  finished: boolean;
  error: string | null;
}

export const DOMAIN_LABELS_VI: Record<string, string> = {
  general: "Phổ thông",
  casual: "Đời thường",
  business: "Công việc / Email",
  tech: "Kỹ thuật / IT",
  academic: "Học thuật",
  finance: "Tài chính",
  auto: "Tự động",
};
