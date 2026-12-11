use anyhow::Result;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::normalize::{extract_leading_domain, normalize_nfc, normalize_pos};
use crate::storage::DictWriter;

/// Phân tích định dạng từ điển Hồ Ngọc Đức (FVDP):
/// `@từ /phiên âm/`
/// `* từ loại`
/// `- nghĩa tiếng Việt/Anh`
/// `=ví dụ+nghĩa ví dụ`
/// `!thành ngữ`
pub fn import_fvdp_file(
    path: &Path,
    direction: &str,
    source_name: &str,
    max_entries: Option<usize>,
    writer: &mut DictWriter<'_>,
) -> Result<usize> {
    let file = File::open(path)?;
    let reader = BufReader::with_capacity(64 * 1024, file);

    let mut imported = 0usize;
    let mut current_entry_id: Option<i64> = None;
    let mut current_word = String::new();
    let mut current_pos = String::from("khác");
    let mut current_domain = "general";
    let mut last_sense_id: Option<i64> = None;
    let mut sort_order = 0i64;

    for line_res in reader.lines() {
        let raw_line = match line_res {
            Ok(l) => l,
            Err(_) => continue,
        };
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }

        if let Some(rest) = line.strip_prefix('@') {
            if let Some(limit) = max_entries {
                if imported >= limit {
                    break;
                }
            }
            let (word, ipa) = parse_header(rest);
            if word.is_empty() || word.len() > 140 {
                current_entry_id = None;
                continue;
            }
            let ipa_uk = if direction == "en_vi" { ipa.as_str() } else { "" };
            let ipa_vi = if direction == "vi_en" { ipa.as_str() } else { "" };

            let entry_id = writer.upsert_entry(
                &word,
                direction,
                ipa_uk,
                "",
                ipa_vi,
                source_name,
                "general",
                &[],
                &[],
                500_000,
            )?;
            current_entry_id = Some(entry_id);
            current_word = word;
            current_pos = "khác".to_string();
            current_domain = "general";
            last_sense_id = None;
            sort_order = 0;
            imported += 1;
            continue;
        }

        let Some(entry_id) = current_entry_id else {
            continue;
        };

        if let Some(pos_raw) = line.strip_prefix('*') {
            let cleaned = pos_raw.trim();
            current_pos = normalize_pos(cleaned).to_string();
        } else if let Some(def_raw) = line.strip_prefix('-') {
            let (dom, clean_def) = extract_leading_domain(def_raw);
            current_domain = dom;
            if !clean_def.is_empty() {
                let sid = writer.insert_sense(
                    entry_id,
                    &current_pos,
                    dom,
                    &clean_def,
                    source_name,
                    sort_order,
                )?;
                sort_order += 1;
                if sid > 0 {
                    last_sense_id = Some(sid);
                }
                if dom != "general" {
                    // Trích xuất nghĩa ngắn làm thuật ngữ chuyên ngành phục vụ dịch ngữ cảnh
                    let clean_target = clean_def
                        .trim_start_matches(|c: char| c == '(' || !c.is_alphanumeric())
                        .split(&[',', ';'][..])
                        .next()
                        .unwrap_or("")
                        .trim();
                    let short_target = strip_leading_paren(&clean_def);
                    let candidate = if short_target.is_empty() {
                        clean_target
                    } else {
                        short_target.split(&[',', ';'][..]).next().unwrap_or("").trim()
                    };
                    if !candidate.is_empty() && candidate.len() <= 60 && !current_word.contains(' ') {
                        let _ = writer.insert_domain_term(
                            &current_word,
                            candidate,
                            direction,
                            dom,
                            &format!("Trích từ {source_name}"),
                        );
                    }
                }
            }
        } else if let Some(ex_raw) = line.strip_prefix('=') {
            if let Some((src_ex, tgt_ex)) = ex_raw.split_once('+') {
                writer.insert_example(
                    entry_id,
                    last_sense_id,
                    src_ex,
                    tgt_ex,
                    direction,
                    current_domain,
                    source_name,
                )?;
            }
        } else if let Some(idiom_raw) = line.strip_prefix('!') {
            let clean_idiom = normalize_nfc(idiom_raw);
            if !clean_idiom.is_empty() {
                writer.insert_sense(
                    entry_id,
                    "thành ngữ",
                    "general",
                    &clean_idiom,
                    source_name,
                    sort_order,
                )?;
                sort_order += 1;
            }
        }
    }

    Ok(imported)
}

fn parse_header(rest: &str) -> (String, String) {
    let trimmed = rest.trim();
    if let Some(slash_start) = trimmed.find('/') {
        let word = normalize_nfc(&trimmed[..slash_start]);
        let after = &trimmed[slash_start + 1..];
        let ipa = if let Some(slash_end) = after.find('/') {
            let raw_ipa = after[..slash_end].trim();
            if raw_ipa.is_empty() {
                String::new()
            } else {
                format!("/{raw_ipa}/")
            }
        } else {
            String::new()
        };
        (word, ipa)
    } else {
        (normalize_nfc(trimmed), String::new())
    }
}

fn strip_leading_paren(s: &str) -> &str {
    let t = s.trim();
    if t.starts_with('(') {
        if let Some(idx) = t.find(')') {
            return t[idx + 1..].trim();
        }
    }
    t
}
