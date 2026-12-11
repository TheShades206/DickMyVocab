use anyhow::Result;
use chrono::Utc;
use rusqlite::params;
use serde::Deserialize;
use std::sync::Arc;

use crate::db::{is_offline_mode, AppState};
use crate::lang::resolve_direction;
use crate::models::{
    ContextComparisonItem, ContextMode, Direction, DirectionMode, TranslateResult,
};

pub mod context_engine;

#[derive(Deserialize)]
struct MyMemoryResp {
    #[serde(rename = "responseData")]
    response_data: Option<MyMemoryData>,
    #[serde(default)]
    matches: Vec<MyMemoryMatch>,
}

#[derive(Deserialize)]
struct MyMemoryData {
    #[serde(rename = "translatedText", default)]
    translated_text: String,
}

#[derive(Deserialize)]
struct MyMemoryMatch {
    #[serde(default)]
    translation: String,
    #[serde(default)]
    subject: Option<String>,
    #[serde(rename = "match", default)]
    score: f64,
}

pub async fn translate_with_context(
    state: &Arc<AppState>,
    source_text: &str,
    dir_mode: DirectionMode,
    ctx_mode: ContextMode,
) -> Result<TranslateResult> {
    let trimmed = source_text.trim();
    if trimmed.is_empty() {
        return Ok(TranslateResult {
            source_text: String::new(),
            translated_text: String::new(),
            direction: "en_vi".to_string(),
            requested_context: ctx_mode.as_str().to_string(),
            resolved_context: ContextMode::Casual.as_str().to_string(),
            engine_used: "none".to_string(),
            is_offline: false,
            from_cache: false,
            adjustments: Vec::new(),
            sensitive_terms: Vec::new(),
            register_notes: Vec::new(),
        });
    }

    // 1. Xác định chiều dịch & ngữ cảnh
    let (direction, resolved_ctx, sensitive_terms) = {
        let dict_guard = state.dict_conn.lock().unwrap();
        let dict_ref = dict_guard.as_ref();
        let dir = resolve_direction(trimmed, dir_mode, dict_ref);
        let ctx = match ctx_mode {
            ContextMode::Auto => context_engine::infer_context(trimmed, dir, dict_ref),
            other => other,
        };
        let terms = context_engine::analyze_sensitive_terms(trimmed, dir, ctx, dict_ref);
        (dir, ctx, terms)
    };

    let force_offline = is_offline_mode(state);

    // 2. Kiểm tra cache cục bộ (chỉ dùng khi đang Online)
    if !force_offline {
        let user_guard = state.user_conn.lock().unwrap();
        if let Ok(cached_json) = user_guard.query_row(
            "SELECT result_json FROM translation_cache WHERE source_text = ?1 AND direction = ?2 AND context_mode = ?3 LIMIT 1",
            params![trimmed, direction.as_str(), resolved_ctx.as_str()],
            |r| r.get::<_, String>(0),
        ) {
            if let Ok(mut parsed) = serde_json::from_str::<TranslateResult>(&cached_json) {
                parsed.from_cache = true;
                parsed.requested_context = ctx_mode.as_str().to_string();
                return Ok(parsed);
            }
        }
    }

    // 3. Nếu đang bật Offline hoàn toàn thì dịch thẳng cục bộ, không gọi mạng
    let (raw_text, is_offline, final_engine) = if force_offline {
        let dict_guard = state.dict_conn.lock().unwrap();
        let offline_txt = match dict_guard.as_ref() {
            Some(conn) => context_engine::offline_context_translate(
                trimmed,
                direction,
                resolved_ctx,
                conn,
            ),
            None => trimmed.to_string(),
        };
        (
            offline_txt,
            true,
            "OfflineContextEngine (Offline Mode)".to_string(),
        )
    } else {
        let (raw_opt, engine_used) =
            fetch_online_translation(&state.http_client, trimmed, direction, resolved_ctx).await;
        match raw_opt {
            Some(t) if !t.trim().is_empty() => (t, false, engine_used),
            _ => {
                let dict_guard = state.dict_conn.lock().unwrap();
                let offline_txt = match dict_guard.as_ref() {
                    Some(conn) => context_engine::offline_context_translate(
                        trimmed,
                        direction,
                        resolved_ctx,
                        conn,
                    ),
                    None => trimmed.to_string(),
                };
                (offline_txt, true, "OfflineContextEngine".to_string())
            }
        }
    };

    // 4. Hậu xử lý: Disambiguation + Văn phong ngữ cảnh
    let (final_text, adjustments, mut register_notes) =
        context_engine::apply_context_post_processing(
            trimmed,
            &raw_text,
            direction,
            resolved_ctx,
            &sensitive_terms,
        );

    if force_offline {
        register_notes.push("Đang bật chế độ Offline hoàn toàn — dịch bằng kho từ điển cục bộ".to_string());
    } else if is_offline {
        register_notes.push("Đang dịch bằng bộ từ điển ngữ cảnh Offline (không có kết nối mạng)".to_string());
    }

    let result = TranslateResult {
        source_text: trimmed.to_string(),
        translated_text: final_text,
        direction: direction.as_str().to_string(),
        requested_context: ctx_mode.as_str().to_string(),
        resolved_context: resolved_ctx.as_str().to_string(),
        engine_used: final_engine,
        is_offline,
        from_cache: false,
        adjustments,
        sensitive_terms,
        register_notes,
    };

    // Lưu cache nếu dịch online thành công
    if !is_offline {
        if let Ok(json) = serde_json::to_string(&result) {
            let user_guard = state.user_conn.lock().unwrap();
            let _ = user_guard.execute(
                "INSERT OR REPLACE INTO translation_cache (source_text, direction, context_mode, result_json, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    trimmed,
                    direction.as_str(),
                    resolved_ctx.as_str(),
                    json,
                    Utc::now().to_rfc3339()
                ],
            );
        }
    }

    Ok(result)
}

pub async fn compare_all_contexts(
    state: &Arc<AppState>,
    source_text: &str,
    dir_mode: DirectionMode,
) -> Result<Vec<ContextComparisonItem>> {
    let contexts = [
        ContextMode::Casual,
        ContextMode::Business,
        ContextMode::Tech,
        ContextMode::Finance,
        ContextMode::Academic,
    ];

    let (r0, r1, r2, r3, r4) = tokio::join!(
        translate_with_context(state, source_text, dir_mode, contexts[0]),
        translate_with_context(state, source_text, dir_mode, contexts[1]),
        translate_with_context(state, source_text, dir_mode, contexts[2]),
        translate_with_context(state, source_text, dir_mode, contexts[3]),
        translate_with_context(state, source_text, dir_mode, contexts[4]),
    );

    let mut out = Vec::new();
    for (ctx, res) in contexts.into_iter().zip([r0, r1, r2, r3, r4]) {
        if let Ok(tr) = res {
            out.push(ContextComparisonItem {
                context: ctx.as_str().to_string(),
                context_label: ctx.label_vi().to_string(),
                translated_text: tr.translated_text,
                adjustments: tr.adjustments,
            });
        }
    }
    Ok(out)
}

async fn fetch_online_translation(
    client: &reqwest::Client,
    text: &str,
    direction: Direction,
    ctx: ContextMode,
) -> (Option<String>, String) {
    let framed = context_engine::build_context_frame(text, direction, ctx);

    let (google_res, mymemory_res) = tokio::join!(
        fetch_google_dict(client, text, direction, framed.as_ref()),
        fetch_mymemory(client, text, direction, ctx)
    );

    if let Some(g) = google_res {
        return (Some(g), "GoogleDict+ContextEngine".to_string());
    }
    if let Some(m) = mymemory_res {
        return (Some(m), "MyMemory+ContextEngine".to_string());
    }
    (None, "none".to_string())
}

async fn fetch_google_dict(
    client: &reqwest::Client,
    text: &str,
    direction: Direction,
    framed: Option<&(String, &'static str)>,
) -> Option<String> {
    let sl = direction.source_lang_code();
    let tl = direction.target_lang_code();

    // Thử gửi bản có khung ngữ cảnh trước để NMT hiểu đúng lĩnh vực
    if let Some((framed_text, expected_prefix)) = framed {
        let url = format!(
            "https://clients5.google.com/translate_a/t?client=dict-chrome-ex&sl={sl}&tl={tl}&q={}",
            urlencoding::encode(framed_text)
        );
        if let Ok(resp) = client
            .get(&url)
            .timeout(std::time::Duration::from_secs(5))
            .send()
            .await
        {
            if resp.status().is_success() {
                if let Ok(raw_body) = resp.text().await {
                    if let Some(decoded) = parse_google_dict_response(&raw_body) {
                        if let Some(unwrapped) =
                            context_engine::unwrap_framed_translation(&decoded, expected_prefix)
                        {
                            return Some(unwrapped);
                        }
                    }
                }
            }
        }
    }

    // Gửi bản trần nếu không dùng khung hoặc khung bị bóc lỗi
    let url = format!(
        "https://clients5.google.com/translate_a/t?client=dict-chrome-ex&sl={sl}&tl={tl}&q={}",
        urlencoding::encode(text)
    );
    let resp = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(5))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body = resp.text().await.ok()?;
    parse_google_dict_response(&body)
}

fn parse_google_dict_response(body: &str) -> Option<String> {
    if let Ok(s) = serde_json::from_str::<String>(body) {
        return Some(s);
    }
    if let Ok(arr) = serde_json::from_str::<Vec<serde_json::Value>>(body) {
        let mut parts = Vec::new();
        for item in arr {
            if let Some(s) = item.as_str() {
                parts.push(s.to_string());
            } else if let Some(inner) = item.as_array() {
                if let Some(first) = inner.first().and_then(|v| v.as_str()) {
                    parts.push(first.to_string());
                }
            }
        }
        let joined = parts.join(" ").trim().to_string();
        if !joined.is_empty() {
            return Some(joined);
        }
    }
    None
}

async fn fetch_mymemory(
    client: &reqwest::Client,
    text: &str,
    direction: Direction,
    ctx: ContextMode,
) -> Option<String> {
    let langpair = format!(
        "{}|{}",
        direction.source_lang_code(),
        direction.target_lang_code()
    );
    let url = format!(
        "https://api.mymemory.translated.net/get?q={}&langpair={}",
        urlencoding::encode(text),
        urlencoding::encode(&langpair)
    );
    let resp = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(6))
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let parsed: MyMemoryResp = resp.json().await.ok()?;

    // Tìm bản dịch trong matches[] có chủ đề khớp với ngữ cảnh đang chọn
    let ctx_subject_keywords: &[&str] = match ctx {
        ContextMode::Tech => &["information_technology", "computer", "software", "tech"],
        ContextMode::Finance => &["finance", "banking", "accounting", "economics"],
        ContextMode::Business => &["business", "commerce", "management"],
        ContextMode::Academic => &["science", "medicine", "law", "academic"],
        _ => &[],
    };

    if !ctx_subject_keywords.is_empty() {
        let mut best_match: Option<(f64, String)> = None;
        for m in &parsed.matches {
            if m.score < 0.72 || m.translation.trim().is_empty() {
                continue;
            }
            let subj = m.subject.as_deref().unwrap_or("").to_lowercase();
            if ctx_subject_keywords.iter().any(|k| subj.contains(k)) {
                if best_match.as_ref().map(|b| m.score > b.0).unwrap_or(true) {
                    best_match = Some((m.score, m.translation.clone()));
                }
            }
        }
        if let Some((_, t)) = best_match {
            return Some(t);
        }
    }

    parsed
        .response_data
        .map(|d| d.translated_text)
        .filter(|s| !s.trim().is_empty())
}
