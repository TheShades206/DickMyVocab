use chrono::Utc;
use rusqlite::params;
use std::sync::Arc;
use tauri::{AppHandle, Manager, State};

use crate::audio::get_or_fetch_audio_base64;
use crate::db::{is_offline_mode, load_settings, save_settings as persist_settings, AppState};
use crate::dictionary::{
    enrich_entry_online, get_entry_detail as query_entry_detail, get_stats as query_stats,
    search_entries as query_search,
};
use crate::models::{
    AppSettings, BookmarkItem, BootstrapStatus, ContextComparisonItem, ContextMode,
    DictionaryStats, DirectionMode, EntryDetail, HistoryItem, OnlineEnrichment, SearchResponse,
    TranslateResult, UpdateInfo,
};
use crate::translator::{compare_all_contexts, translate_with_context};
use crate::updater::{
    check_for_updates as fetch_latest_update, download_and_install_update as run_update_installer,
};

#[tauri::command]
pub fn get_bootstrap_status(state: State<'_, Arc<AppState>>) -> BootstrapStatus {
    state.bootstrap_status.lock().unwrap().clone()
}

#[tauri::command]
pub fn get_dictionary_stats(state: State<'_, Arc<AppState>>) -> Result<DictionaryStats, String> {
    let guard = state.dict_conn.lock().unwrap();
    let Some(conn) = guard.as_ref() else {
        return Err("Kho từ điển đang được giải nén hoặc chưa sẵn sàng".to_string());
    };
    query_stats(conn).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn search_dictionary(
    state: State<'_, Arc<AppState>>,
    query: String,
    direction_mode: DirectionMode,
    domain_filter: Option<String>,
    limit: Option<usize>,
) -> Result<SearchResponse, String> {
    let state_arc = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let guard = state_arc.dict_conn.lock().unwrap();
        let Some(conn) = guard.as_ref() else {
            return Err("Kho từ điển chưa sẵn sàng".to_string());
        };
        query_search(
            conn,
            &query,
            direction_mode,
            domain_filter.as_deref(),
            limit.unwrap_or(28),
        )
        .map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_entry_detail(
    state: State<'_, Arc<AppState>>,
    entry_id: i64,
) -> Result<EntryDetail, String> {
    let state_arc = state.inner().clone();
    tokio::task::spawn_blocking(move || {
        let dict_guard = state_arc.dict_conn.lock().unwrap();
        let Some(dict_conn) = dict_guard.as_ref() else {
            return Err("Kho từ điển chưa sẵn sàng".to_string());
        };
        let user_guard = state_arc.user_conn.lock().unwrap();
        query_entry_detail(dict_conn, &user_guard, entry_id).map_err(|e| e.to_string())
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn enrich_entry(
    state: State<'_, Arc<AppState>>,
    word: String,
    direction: String,
) -> Result<OnlineEnrichment, String> {
    if is_offline_mode(&state) {
        return Ok(OnlineEnrichment {
            ipa_uk: None,
            ipa_us: None,
            audio_uk_url: None,
            audio_us_url: None,
            extra_synonyms: Vec::new(),
            extra_antonyms: Vec::new(),
            extra_english_defs: Vec::new(),
        });
    }
    enrich_entry_online(&state.http_client, &word, &direction)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn translate_context(
    state: State<'_, Arc<AppState>>,
    source_text: String,
    direction_mode: DirectionMode,
    context_mode: ContextMode,
) -> Result<TranslateResult, String> {
    translate_with_context(&state, &source_text, direction_mode, context_mode)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn compare_contexts(
    state: State<'_, Arc<AppState>>,
    source_text: String,
    direction_mode: DirectionMode,
) -> Result<Vec<ContextComparisonItem>, String> {
    compare_all_contexts(&state, &source_text, direction_mode)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn get_history(
    state: State<'_, Arc<AppState>>,
    limit: Option<usize>,
) -> Result<Vec<HistoryItem>, String> {
    let conn = state.user_conn.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, word, direction, entry_id, created_at FROM history ORDER BY id DESC LIMIT ?1")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![limit.unwrap_or(40) as i64], |r| {
            Ok(HistoryItem {
                id: r.get(0)?,
                word: r.get(1)?,
                direction: r.get(2)?,
                entry_id: r.get(3)?,
                created_at: r.get(4)?,
            })
        })
        .map_err(|e| e.to_string())?;
    Ok(rows.flatten().collect())
}

#[tauri::command]
pub fn add_history(
    state: State<'_, Arc<AppState>>,
    word: String,
    direction: String,
    entry_id: Option<i64>,
) -> Result<(), String> {
    let w = word.trim();
    if w.is_empty() {
        return Ok(());
    }
    let conn = state.user_conn.lock().unwrap();
    // Xóa bản ghi trùng ngay trước đó để lịch sử gọn gàng
    let _ = conn.execute(
        "DELETE FROM history WHERE word = ?1 AND direction = ?2",
        params![w, direction],
    );
    conn.execute(
        "INSERT INTO history (word, direction, entry_id, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![w, direction, entry_id, Utc::now().to_rfc3339()],
    )
    .map_err(|e| e.to_string())?;
    // Giữ tối đa 200 mục lịch sử
    let _ = conn.execute(
        "DELETE FROM history WHERE id NOT IN (SELECT id FROM history ORDER BY id DESC LIMIT 200)",
        [],
    );
    Ok(())
}

#[tauri::command]
pub fn clear_history(state: State<'_, Arc<AppState>>) -> Result<(), String> {
    let conn = state.user_conn.lock().unwrap();
    conn.execute("DELETE FROM history", [])
        .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn get_bookmarks(state: State<'_, Arc<AppState>>) -> Result<Vec<BookmarkItem>, String> {
    let conn = state.user_conn.lock().unwrap();
    let mut stmt = conn
        .prepare("SELECT id, entry_id, word, direction, ipa, preview, note, created_at FROM bookmarks ORDER BY id DESC")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |r| {
            Ok(BookmarkItem {
                id: r.get(0)?,
                entry_id: r.get(1)?,
                word: r.get(2)?,
                direction: r.get(3)?,
                ipa: r.get(4)?,
                preview: r.get(5)?,
                note: r.get(6)?,
                created_at: r.get(7)?,
            })
        })
        .map_err(|e| e.to_string())?;
    Ok(rows.flatten().collect())
}

#[tauri::command]
pub fn toggle_bookmark(
    state: State<'_, Arc<AppState>>,
    entry_id: Option<i64>,
    word: String,
    direction: String,
    ipa: String,
    preview: String,
) -> Result<bool, String> {
    let conn = state.user_conn.lock().unwrap();
    let exists: bool = conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM bookmarks WHERE word = ?1 AND direction = ?2)",
            params![word, direction],
            |r| r.get(0),
        )
        .unwrap_or(false);

    if exists {
        conn.execute(
            "DELETE FROM bookmarks WHERE word = ?1 AND direction = ?2",
            params![word, direction],
        )
        .map_err(|e| e.to_string())?;
        Ok(false)
    } else {
        conn.execute(
            "INSERT INTO bookmarks (entry_id, word, direction, ipa, preview, note, created_at) VALUES (?1, ?2, ?3, ?4, ?5, '', ?6)",
            params![entry_id, word, direction, ipa, preview, Utc::now().to_rfc3339()],
        )
        .map_err(|e| e.to_string())?;
        Ok(true)
    }
}

#[tauri::command]
pub fn update_bookmark_note(
    state: State<'_, Arc<AppState>>,
    word: String,
    direction: String,
    note: String,
) -> Result<(), String> {
    let conn = state.user_conn.lock().unwrap();
    conn.execute(
        "UPDATE bookmarks SET note = ?1 WHERE word = ?2 AND direction = ?3",
        params![note, word, direction],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn export_bookmarks(state: State<'_, Arc<AppState>>, format: String) -> Result<String, String> {
    let items = get_bookmarks(state)?;
    if format.eq_ignore_ascii_case("csv") {
        let mut lines = vec!["word,direction,ipa,preview,note,created_at".to_string()];
        for b in items {
            let row = [
                csv_escape(&b.word),
                csv_escape(&b.direction),
                csv_escape(&b.ipa),
                csv_escape(&b.preview),
                csv_escape(&b.note),
                csv_escape(&b.created_at),
            ]
            .join(",");
            lines.push(row);
        }
        Ok(lines.join("\n"))
    } else {
        serde_json::to_string_pretty(&items).map_err(|e| e.to_string())
    }
}

fn csv_escape(s: &str) -> String {
    let escaped = s.replace('"', "\"\"");
    format!("\"{escaped}\"")
}

#[tauri::command]
pub fn get_settings(state: State<'_, Arc<AppState>>) -> AppSettings {
    let conn = state.user_conn.lock().unwrap();
    load_settings(&conn)
}

#[tauri::command]
pub fn save_settings(
    state: State<'_, Arc<AppState>>,
    settings: AppSettings,
) -> Result<(), String> {
    let conn = state.user_conn.lock().unwrap();
    persist_settings(&conn, &settings).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn fetch_pronunciation_audio(
    state: State<'_, Arc<AppState>>,
    audio_url: String,
) -> Result<String, String> {
    let offline_only = is_offline_mode(&state);
    get_or_fetch_audio_base64(
        &state.http_client,
        &state.paths.audio_dir,
        &audio_url,
        offline_only,
    )
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn hide_quick_popup(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("quick-lookup") {
        win.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub fn open_main_with_word(app: AppHandle, word: String) -> Result<(), String> {
    if let Some(main_win) = app.get_webview_window("main") {
        let _ = main_win.show();
        let _ = main_win.unminimize();
        let _ = main_win.set_focus();
        use tauri::Emitter;
        let _ = main_win.emit("open-lookup-word", word);
    }
    if let Some(quick_win) = app.get_webview_window("quick-lookup") {
        let _ = quick_win.hide();
    }
    Ok(())
}

#[tauri::command]
pub async fn check_for_updates(state: State<'_, Arc<AppState>>) -> Result<UpdateInfo, String> {
    if is_offline_mode(&state) {
        return Err("Đang ở chế độ Offline hoàn toàn. Hãy chuyển sang Online để kiểm tra bản cập nhật.".to_string());
    }
    fetch_latest_update(&state.http_client)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn download_and_install_update(
    app: AppHandle,
    state: State<'_, Arc<AppState>>,
    download_url: String,
    asset_name: String,
) -> Result<(), String> {
    run_update_installer(app, state.http_client.clone(), download_url, asset_name)
        .await
        .map_err(|e| e.to_string())
}

const ICON_LIGHT_BYTES: &[u8] = include_bytes!("../icons/logo-light.png");
const ICON_DARK_BYTES: &[u8] = include_bytes!("../icons/logo-dark.png");

pub(crate) fn apply_window_theme_icon(app: &AppHandle, theme: &str) -> Result<(), String> {
    let bytes = if theme == "dark" {
        ICON_DARK_BYTES
    } else {
        ICON_LIGHT_BYTES
    };
    let img = tauri::image::Image::from_bytes(bytes).map_err(|e| e.to_string())?;
    for label in ["main", "quick-lookup"] {
        if let Some(win) = app.get_webview_window(label) {
            let _ = win.set_icon(img.clone());
        }
    }
    Ok(())
}

#[tauri::command]
pub fn set_window_theme_icon(app: AppHandle, theme: String) -> Result<(), String> {
    apply_window_theme_icon(&app, &theme)
}
