use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub mod audio;
pub mod commands;
pub mod db;
pub mod dictionary;
pub mod lang;
pub mod models;
pub mod translator;
pub mod updater;

use db::{bootstrap_dictionary_blocking, init_user_db, load_settings, AppPaths, AppState};
use models::BootstrapStatus;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let paths = AppPaths::resolve().expect("Không thể xác định thư mục dữ liệu DickMyVocab");
    let user_conn = init_user_db(&paths.user_db_path).expect("Không thể mở user_data.db");
    let saved_settings = load_settings(&user_conn);

    let http_client = reqwest::Client::builder()
        .user_agent(concat!(
            "DickMyVocab/",
            env!("CARGO_PKG_VERSION"),
            " (Windows Desktop Dictionary)"
        ))
        .build()
        .expect("Không thể khởi tạo HTTP client");

    let state = Arc::new(AppState {
        dict_conn: Mutex::new(None),
        user_conn: Mutex::new(user_conn),
        bootstrap_status: Mutex::new(BootstrapStatus {
            ready: false,
            extracting: true,
            percent: 0,
            message: "Đang chuẩn bị kho từ điển...".to_string(),
        }),
        paths,
        http_client,
    });

    let state_for_setup = Arc::clone(&state);
    let shortcut_str = saved_settings.quick_shortcut.clone();
    let initial_theme = saved_settings.theme.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, _shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        if let Some(win) = app.get_webview_window("quick-lookup") {
                            let is_visible = win.is_visible().unwrap_or(false);
                            if is_visible {
                                let _ = win.hide();
                            } else {
                                let clip_text = app.clipboard().read_text().unwrap_or_default();
                                let _ = win.show();
                                let _ = win.set_focus();
                                let _ = win.emit("quick-lookup-clipboard", clip_text);
                            }
                        }
                    }
                })
                .build(),
        )
        .manage(state)
        .setup(move |app| {
            // Đăng ký phím tắt toàn cục một cách an toàn (không crash nếu ứng dụng khác đã chiếm phím tắt)
            if let Err(err) = app.global_shortcut().register(shortcut_str.as_str()) {
                eprintln!("[DickMyVocab] Cảnh báo: không đăng ký được phím tắt {shortcut_str}: {err}");
            }

            let _ = commands::apply_window_theme_icon(app.handle(), &initial_theme);

            let app_handle = app.handle().clone();
            let state_bg = Arc::clone(&state_for_setup);
            std::thread::spawn(move || {
                if let Err(err) = bootstrap_dictionary_blocking(&app_handle, &state_bg) {
                    eprintln!("[DickMyVocab] Lỗi khởi tạo dictionary.db: {err}");
                    let mut st = state_bg.bootstrap_status.lock().unwrap();
                    st.ready = false;
                    st.extracting = false;
                    st.message = format!("Lỗi giải nén từ điển: {err}");
                    let _ = app_handle.emit("dict-extract-progress", &*st);
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_bootstrap_status,
            commands::get_dictionary_stats,
            commands::search_dictionary,
            commands::get_entry_detail,
            commands::enrich_entry,
            commands::translate_context,
            commands::compare_contexts,
            commands::get_history,
            commands::add_history,
            commands::clear_history,
            commands::get_bookmarks,
            commands::toggle_bookmark,
            commands::update_bookmark_note,
            commands::export_bookmarks,
            commands::get_settings,
            commands::save_settings,
            commands::fetch_pronunciation_audio,
            commands::hide_quick_popup,
            commands::open_main_with_word,
            commands::check_for_updates,
            commands::download_and_install_update,
            commands::set_window_theme_icon,
        ])
        .run(tauri::generate_context!())
        .expect("Lỗi khi chạy ứng dụng DickMyVocab");
}
