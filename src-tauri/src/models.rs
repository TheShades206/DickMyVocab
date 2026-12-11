use serde::{Deserialize, Serialize};

/// Ràng buộc cứng chỉ hỗ trợ 2 chiều Tiếng Anh <-> Tiếng Việt.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    EnVi,
    ViEn,
}

impl Direction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Direction::EnVi => "en_vi",
            Direction::ViEn => "vi_en",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "en_vi" | "en-vi" | "EnVi" => Some(Direction::EnVi),
            "vi_en" | "vi-en" | "ViEn" => Some(Direction::ViEn),
            _ => None,
        }
    }

    pub fn source_lang_code(&self) -> &'static str {
        match self {
            Direction::EnVi => "en",
            Direction::ViEn => "vi",
        }
    }

    pub fn target_lang_code(&self) -> &'static str {
        match self {
            Direction::EnVi => "vi",
            Direction::ViEn => "en",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DirectionMode {
    Auto,
    EnVi,
    ViEn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ContextMode {
    Auto,
    Casual,
    Business,
    Tech,
    Academic,
    Finance,
}

impl ContextMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            ContextMode::Auto => "auto",
            ContextMode::Casual => "casual",
            ContextMode::Business => "business",
            ContextMode::Tech => "tech",
            ContextMode::Academic => "academic",
            ContextMode::Finance => "finance",
        }
    }

    pub fn label_vi(&self) -> &'static str {
        match self {
            ContextMode::Auto => "Tự động",
            ContextMode::Casual => "Đời thường",
            ContextMode::Business => "Công việc / Email",
            ContextMode::Tech => "Kỹ thuật / IT",
            ContextMode::Academic => "Học thuật",
            ContextMode::Finance => "Tài chính / Kinh doanh",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BootstrapStatus {
    pub ready: bool,
    pub extracting: bool,
    pub percent: u8,
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DictionaryStats {
    pub entry_count: i64,
    pub en_vi_count: i64,
    pub vi_en_count: i64,
    pub sense_count: i64,
    pub example_count: i64,
    pub domain_term_count: i64,
    pub sources: Vec<String>,
    pub profile: String,
    pub version: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SearchHit {
    pub id: i64,
    pub word: String,
    pub direction: String,
    pub ipa: String,
    pub preview: String,
    pub sources: Vec<String>,
    pub domains: Vec<String>,
    pub match_kind: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SearchResponse {
    pub detected_direction: String,
    pub hits: Vec<SearchHit>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SenseItem {
    pub id: i64,
    pub pos: String,
    pub domain: String,
    pub definition: String,
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ExampleItem {
    pub id: i64,
    pub source_text: String,
    pub target_text: String,
    pub direction: String,
    pub domain: String,
    pub source: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContextNuanceItem {
    pub domain: String,
    pub target_term: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct EntryDetail {
    pub id: i64,
    pub word: String,
    pub direction: String,
    pub ipa_uk: String,
    pub ipa_us: String,
    pub ipa_vi: String,
    pub sources: Vec<String>,
    pub domains: Vec<String>,
    pub synonyms: Vec<String>,
    pub antonyms: Vec<String>,
    pub senses: Vec<SenseItem>,
    pub examples: Vec<ExampleItem>,
    pub context_nuances: Vec<ContextNuanceItem>,
    pub is_bookmarked: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OnlineEnrichment {
    pub ipa_uk: Option<String>,
    pub ipa_us: Option<String>,
    pub audio_uk_url: Option<String>,
    pub audio_us_url: Option<String>,
    pub extra_synonyms: Vec<String>,
    pub extra_antonyms: Vec<String>,
    pub extra_english_defs: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContextAdjustment {
    pub source_term: String,
    pub chosen_translation: String,
    pub domain: String,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TermDomainMeaning {
    pub domain: String,
    pub meaning: String,
    pub note: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SensitiveTerm {
    pub term: String,
    pub start_char: usize,
    pub end_char: usize,
    pub active_domain: String,
    pub active_meaning: String,
    pub other_meanings: Vec<TermDomainMeaning>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TranslateResult {
    pub source_text: String,
    pub translated_text: String,
    pub direction: String,
    pub requested_context: String,
    pub resolved_context: String,
    pub engine_used: String,
    pub is_offline: bool,
    pub from_cache: bool,
    pub adjustments: Vec<ContextAdjustment>,
    pub sensitive_terms: Vec<SensitiveTerm>,
    pub register_notes: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ContextComparisonItem {
    pub context: String,
    pub context_label: String,
    pub translated_text: String,
    pub adjustments: Vec<ContextAdjustment>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HistoryItem {
    pub id: i64,
    pub word: String,
    pub direction: String,
    pub entry_id: Option<i64>,
    pub created_at: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BookmarkItem {
    pub id: i64,
    pub entry_id: Option<i64>,
    pub word: String,
    pub direction: String,
    pub ipa: String,
    pub preview: String,
    pub note: String,
    pub created_at: String,
}

fn default_true() -> bool {
    true
}

fn default_ui_scale() -> u16 {
    100
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme: String,
    pub font_size: String,
    pub online_enrichment: bool,
    pub quick_shortcut: String,
    pub default_context: String,
    #[serde(default = "default_true")]
    pub auto_check_updates: bool,
    #[serde(default)]
    pub offline_mode: bool,
    #[serde(default = "default_ui_scale")]
    pub ui_scale: u16,
    #[serde(default)]
    pub sidebar_expanded: bool,
    #[serde(default = "default_true")]
    pub show_changelog_on_launch: bool,
    #[serde(default)]
    pub last_seen_changelog_version: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme: "light".to_string(),
            font_size: "medium".to_string(),
            online_enrichment: true,
            quick_shortcut: "CommandOrControl+Shift+D".to_string(),
            default_context: "auto".to_string(),
            auto_check_updates: true,
            offline_mode: false,
            ui_scale: 100,
            sidebar_expanded: false,
            show_changelog_on_launch: true,
            last_seen_changelog_version: String::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_name: String,
    pub release_notes: String,
    pub published_at: String,
    pub html_url: String,
    pub download_url: Option<String>,
    pub asset_name: Option<String>,
    pub asset_size: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct UpdateDownloadProgress {
    pub percent: u8,
    pub downloaded_bytes: u64,
    pub total_bytes: u64,
    pub status: String,
    pub finished: bool,
    pub error: Option<String>,
}
