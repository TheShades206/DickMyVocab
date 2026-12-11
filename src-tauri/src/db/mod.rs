use anyhow::{Context, Result};
use rusqlite::{Connection, OpenFlags};
use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager};

use crate::models::{AppSettings, BootstrapStatus};

pub struct AppState {
    pub dict_conn: Mutex<Option<Connection>>,
    pub user_conn: Mutex<Connection>,
    pub bootstrap_status: Mutex<BootstrapStatus>,
    pub paths: AppPaths,
    pub http_client: reqwest::Client,
}

#[derive(Clone, Debug)]
pub struct AppPaths {
    pub data_dir: PathBuf,
    pub dict_db_path: PathBuf,
    pub user_db_path: PathBuf,
    pub audio_dir: PathBuf,
    pub version_marker_path: PathBuf,
}

impl AppPaths {
    pub fn resolve() -> Result<Self> {
        let base = dirs::data_local_dir()
            .or_else(|| std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.to_path_buf())))
            .unwrap_or_else(|| PathBuf::from("."));
        let data_dir = base.join("DickMyVocab");
        std::fs::create_dir_all(&data_dir)?;
        let audio_dir = data_dir.join("audio");
        std::fs::create_dir_all(&audio_dir)?;

        Ok(Self {
            dict_db_path: data_dir.join("dictionary.db"),
            user_db_path: data_dir.join("user_data.db"),
            version_marker_path: data_dir.join(".dict_version"),
            audio_dir,
            data_dir,
        })
    }
}

pub fn init_user_db(path: &Path) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(
        r#"
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA cache_size = -4000;
        PRAGMA temp_store = FILE;

        CREATE TABLE IF NOT EXISTS history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            word TEXT NOT NULL,
            direction TEXT NOT NULL,
            entry_id INTEGER,
            created_at TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_history_created ON history(id DESC);

        CREATE TABLE IF NOT EXISTS bookmarks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            entry_id INTEGER,
            word TEXT NOT NULL,
            direction TEXT NOT NULL,
            ipa TEXT NOT NULL DEFAULT '',
            preview TEXT NOT NULL DEFAULT '',
            note TEXT NOT NULL DEFAULT '',
            created_at TEXT NOT NULL,
            UNIQUE(word, direction)
        );

        CREATE TABLE IF NOT EXISTS translation_cache (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            source_text TEXT NOT NULL,
            direction TEXT NOT NULL,
            context_mode TEXT NOT NULL,
            result_json TEXT NOT NULL,
            created_at TEXT NOT NULL,
            UNIQUE(source_text, direction, context_mode)
        );

        CREATE TABLE IF NOT EXISTS settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        "#,
    )?;
    Ok(conn)
}

pub fn open_dict_readonly(path: &Path) -> Result<Connection> {
    let conn = Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
    )?;
    conn.execute_batch(
        r#"
        PRAGMA cache_size = -16000;
        PRAGMA mmap_size = 0;
        PRAGMA temp_store = FILE;
        "#,
    )?;
    Ok(conn)
}

/// Tìm đường dẫn file nén `dictionary.db.zst` trong môi trường cài đặt, portable hoặc dev.
pub fn locate_compressed_dict(app: &AppHandle) -> Option<PathBuf> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(res_dir) = app.path().resource_dir() {
        candidates.push(res_dir.join("resources").join("dictionary.db.zst"));
        candidates.push(res_dir.join("dictionary.db.zst"));
    }
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            candidates.push(exe_dir.join("resources").join("dictionary.db.zst"));
            candidates.push(exe_dir.join("dictionary.db.zst"));
        }
    }
    // Đường dẫn dev khi chạy `cargo tauri dev`
    candidates.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources").join("dictionary.db.zst"));

    candidates.into_iter().find(|p| {
        p.exists() && std::fs::metadata(p).map(|m| m.len() > 1024).unwrap_or(false)
    })
}

/// Giải nén `dictionary.db.zst` lần đầu sang `%LOCALAPPDATA%\DickMyVocab\dictionary.db` (streaming, ít tốn RAM).
pub fn bootstrap_dictionary_blocking(app: &AppHandle, state: &Arc<AppState>) -> Result<()> {
    let Some(zst_path) = locate_compressed_dict(app) else {
        // Thử mở DB nếu người dùng đã đặt sẵn `dictionary.db`
        if state.paths.dict_db_path.exists() {
            let conn = open_dict_readonly(&state.paths.dict_db_path)?;
            *state.dict_conn.lock().unwrap() = Some(conn);
            update_status(app, state, true, false, 100, "Sẵn sàng tra cứu");
            return Ok(());
        }
        update_status(
            app,
            state,
            false,
            false,
            0,
            "Chưa tìm thấy gói dữ liệu dictionary.db.zst. Vui lòng chạy build-dict trước.",
        );
        return Ok(());
    };

    let meta = std::fs::metadata(&zst_path)?;
    let sig = format!(
        "{}-{}",
        meta.len(),
        meta.modified()
            .ok()
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0)
    );

    let already_ready = state.paths.dict_db_path.exists()
        && std::fs::metadata(&state.paths.dict_db_path)
            .map(|m| m.len() > 100_000)
            .unwrap_or(false)
        && std::fs::read_to_string(&state.paths.version_marker_path)
            .map(|s| s.trim() == sig)
            .unwrap_or(false);

    if already_ready {
        let conn = open_dict_readonly(&state.paths.dict_db_path)?;
        *state.dict_conn.lock().unwrap() = Some(conn);
        update_status(app, state, true, false, 100, "Sẵn sàng tra cứu");
        return Ok(());
    }

    update_status(
        app,
        state,
        false,
        true,
        2,
        "Đang giải nén kho từ điển song ngữ Anh – Việt...",
    );

    let total_compressed = meta.len().max(1);
    let in_file = File::open(&zst_path).context("Không mở được dictionary.db.zst")?;
    let reader = ProgressReader {
        inner: BufReader::with_capacity(128 * 1024, in_file),
        read_bytes: 0,
        total_bytes: total_compressed,
        last_pct: 2,
        app: app.clone(),
        state: Arc::clone(state),
    };

    let tmp_db = state.paths.dict_db_path.with_extension("db.tmp");
    if tmp_db.exists() {
        let _ = std::fs::remove_file(&tmp_db);
    }
    let out_file = File::create(&tmp_db)?;
    let mut writer = BufWriter::with_capacity(256 * 1024, out_file);
    let mut decoder = zstd::stream::read::Decoder::new(reader)?;
    std::io::copy(&mut decoder, &mut writer)?;
    writer.flush()?;
    drop(writer);
    drop(decoder);

    if state.paths.dict_db_path.exists() {
        let _ = std::fs::remove_file(&state.paths.dict_db_path);
    }
    std::fs::rename(&tmp_db, &state.paths.dict_db_path)?;
    std::fs::write(&state.paths.version_marker_path, &sig)?;

    let conn = open_dict_readonly(&state.paths.dict_db_path)?;
    *state.dict_conn.lock().unwrap() = Some(conn);
    update_status(app, state, true, false, 100, "Kho từ điển đã sẵn sàng");
    Ok(())
}

fn update_status(
    app: &AppHandle,
    state: &Arc<AppState>,
    ready: bool,
    extracting: bool,
    percent: u8,
    message: &str,
) {
    let status = BootstrapStatus {
        ready,
        extracting,
        percent,
        message: message.to_string(),
    };
    *state.bootstrap_status.lock().unwrap() = status.clone();
    let _ = app.emit("dict-extract-progress", &status);
}

struct ProgressReader<R: Read> {
    inner: R,
    read_bytes: u64,
    total_bytes: u64,
    last_pct: u8,
    app: AppHandle,
    state: Arc<AppState>,
}

impl<R: Read> Read for ProgressReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.read_bytes += n as u64;
        let pct = ((self.read_bytes.saturating_mul(96)) / self.total_bytes).min(98) as u8;
        if pct >= self.last_pct + 3 {
            self.last_pct = pct;
            update_status(
                &self.app,
                &self.state,
                false,
                true,
                pct,
                "Đang giải nén kho từ điển song ngữ Anh – Việt...",
            );
        }
        Ok(n)
    }
}

pub fn load_settings(conn: &Connection) -> AppSettings {
    let mut settings = AppSettings::default();
    let Ok(mut stmt) = conn.prepare("SELECT key, value FROM settings") else {
        return settings;
    };
    let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) else {
        return settings;
    };
    for row in rows.flatten() {
        match row.0.as_str() {
            "theme" => settings.theme = row.1,
            "font_size" => settings.font_size = row.1,
            "online_enrichment" => settings.online_enrichment = row.1 == "true",
            "quick_shortcut" => settings.quick_shortcut = row.1,
            "default_context" => settings.default_context = row.1,
            "auto_check_updates" => settings.auto_check_updates = row.1 != "false",
            "offline_mode" => settings.offline_mode = row.1 == "true",
            "ui_scale" => {
                if let Ok(v) = row.1.parse::<u16>() {
                    settings.ui_scale = v.clamp(85, 130);
                }
            }
            "sidebar_expanded" => settings.sidebar_expanded = row.1 == "true",
            "show_changelog_on_launch" => settings.show_changelog_on_launch = row.1 != "false",
            "last_seen_changelog_version" => settings.last_seen_changelog_version = row.1,
            _ => {}
        }
    }
    settings
}

pub fn save_settings(conn: &Connection, settings: &AppSettings) -> Result<()> {
    let scale_str = settings.ui_scale.clamp(85, 130).to_string();
    let pairs = [
        ("theme", settings.theme.as_str()),
        ("font_size", settings.font_size.as_str()),
        (
            "online_enrichment",
            if settings.online_enrichment { "true" } else { "false" },
        ),
        ("quick_shortcut", settings.quick_shortcut.as_str()),
        ("default_context", settings.default_context.as_str()),
        (
            "auto_check_updates",
            if settings.auto_check_updates { "true" } else { "false" },
        ),
        (
            "offline_mode",
            if settings.offline_mode { "true" } else { "false" },
        ),
        ("ui_scale", scale_str.as_str()),
        (
            "sidebar_expanded",
            if settings.sidebar_expanded { "true" } else { "false" },
        ),
        (
            "show_changelog_on_launch",
            if settings.show_changelog_on_launch { "true" } else { "false" },
        ),
        (
            "last_seen_changelog_version",
            settings.last_seen_changelog_version.as_str(),
        ),
    ];
    for (k, v) in pairs {
        conn.execute(
            "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
            rusqlite::params![k, v],
        )?;
    }
    Ok(())
}

/// Kiểm tra nhanh ứng dụng có đang bật chế độ Offline hoàn toàn hay không.
pub fn is_offline_mode(state: &AppState) -> bool {
    let conn = state.user_conn.lock().unwrap();
    conn.query_row(
        "SELECT value FROM settings WHERE key = 'offline_mode'",
        [],
        |r| r.get::<_, String>(0),
    )
    .map(|v| v == "true")
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_settings_roundtrip_v020_fields() {
        let tmp = std::env::temp_dir().join("dickmyvocab_test_settings_v020.db");
        let _ = std::fs::remove_file(&tmp);
        let conn = init_user_db(&tmp).unwrap();

        let custom = AppSettings {
            theme: "dark".to_string(),
            font_size: "xlarge".to_string(),
            online_enrichment: false,
            quick_shortcut: "CommandOrControl+Shift+D".to_string(),
            default_context: "tech".to_string(),
            auto_check_updates: false,
            offline_mode: true,
            ui_scale: 120,
            sidebar_expanded: true,
            show_changelog_on_launch: false,
            last_seen_changelog_version: "0.2.0".to_string(),
        };
        save_settings(&conn, &custom).unwrap();
        let loaded = load_settings(&conn);

        assert_eq!(loaded.theme, "dark");
        assert_eq!(loaded.font_size, "xlarge");
        assert!(!loaded.online_enrichment);
        assert!(!loaded.auto_check_updates);
        assert!(loaded.offline_mode);
        assert_eq!(loaded.ui_scale, 120);
        assert!(loaded.sidebar_expanded);
        assert!(!loaded.show_changelog_on_launch);
        assert_eq!(loaded.last_seen_changelog_version, "0.2.0");

        drop(conn);
        let _ = std::fs::remove_file(&tmp);
    }
}
