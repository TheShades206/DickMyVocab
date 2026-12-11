use anyhow::Result;
use serde::Deserialize;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::normalize::{classify_domain_hint, normalize_nfc, normalize_pos};
use crate::storage::DictWriter;

#[derive(Deserialize, Default)]
struct ScienceEntry {
    #[serde(default)]
    word: String,
    #[serde(default)]
    vi: String,
    #[serde(default)]
    en: String,
    #[serde(default)]
    pos: String,
    #[serde(default)]
    ipa: String,
    #[serde(default)]
    example: String,
}

/// Parse kho Wiktionary Việt-Anh trích xuất từ `Trannosaur/published_dicts/vi2enwikitxt.txt`.
/// Định dạng mỗi dòng TSV: `word \t ipa \t html_defs \t tags`
pub fn import_wiktionary_vi_en_tsv(
    path: &Path,
    writer: &mut DictWriter<'_>,
) -> Result<usize> {
    let file = File::open(path)?;
    let reader = BufReader::with_capacity(64 * 1024, file);
    let mut imported = 0usize;

    for line_res in reader.lines() {
        let Ok(raw_line) = line_res else { continue };
        if raw_line.trim().is_empty() {
            continue;
        }
        let cols: Vec<&str> = raw_line.split('\t').collect();
        if cols.len() < 3 {
            continue;
        }

        let word = normalize_nfc(cols[0]);
        if word.is_empty() || word.len() > 140 {
            continue;
        }
        let ipa_vi = normalize_nfc(cols[1]);
        let defs_blob = cols[2];
        let tags = cols.get(3).copied().unwrap_or("");
        let primary_domain = classify_domain_hint(tags);

        let entry_id = writer.upsert_entry(
            &word,
            "vi_en",
            "",
            "",
            &ipa_vi,
            "Wiktionary-EN",
            primary_domain,
            &[],
            &[],
            300_000,
        )?;

        let mut sort_order = 120i64;
        let mut last_sense_id: Option<i64> = None;
        let mut pending_example: Option<String> = None;

        for seg in defs_blob.split("<br />") {
            let trimmed = seg.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(ex_txt) = trimmed.strip_prefix("> example:") {
                pending_example = Some(normalize_nfc(ex_txt));
                continue;
            }
            if let Some(mean_txt) = trimmed.strip_prefix("> meaning:") {
                if let Some(src_ex) = pending_example.take() {
                    let tgt_ex = normalize_nfc(mean_txt);
                    if !src_ex.is_empty() && !tgt_ex.is_empty() {
                        let _ = writer.insert_example(
                            entry_id,
                            last_sense_id,
                            &src_ex,
                            &tgt_ex,
                            "vi_en",
                            primary_domain,
                            "Wiktionary-EN",
                        );
                    }
                }
                continue;
            }
            pending_example = None;

            // Tách dạng `1. (verb) to do something`
            let (pos, clean_def) = parse_numbered_sense(trimmed);
            if clean_def.is_empty() {
                continue;
            }
            let sid = writer.insert_sense(
                entry_id,
                pos,
                primary_domain,
                &clean_def,
                "Wiktionary-EN",
                sort_order,
            )?;
            sort_order += 1;
            if sid > 0 {
                last_sense_id = Some(sid);
            }
        }
        imported += 1;
    }

    Ok(imported)
}

/// Parse tập cặp thuật ngữ song ngữ Wikipedia Việt <-> Anh (`vi \t en`), lọc bỏ rác & danh sách dài.
pub fn import_wikipedia_bilingual_tsv(
    path: &Path,
    max_pairs: usize,
    writer: &mut DictWriter<'_>,
) -> Result<usize> {
    let file = File::open(path)?;
    let reader = BufReader::with_capacity(128 * 1024, file);
    let mut imported_pairs = 0usize;

    for line_res in reader.lines() {
        if imported_pairs >= max_pairs {
            break;
        }
        let Ok(raw_line) = line_res else { continue };
        let Some((vi_raw, en_raw)) = raw_line.split_once('\t') else {
            continue;
        };

        let vi = normalize_nfc(vi_raw);
        let en = normalize_nfc(en_raw);

        if !is_clean_bilingual_pair(&vi, &en) {
            continue;
        }

        // Nạp chiều Anh -> Việt
        let en_id = writer.upsert_entry(
            &en,
            "en_vi",
            "",
            "",
            "",
            "Wikipedia-Lexicon",
            "general",
            &[],
            &[],
            800_000,
        )?;
        writer.insert_sense(en_id, "thuật ngữ", "general", &vi, "Wikipedia-Lexicon", 500)?;

        // Nạp chiều Việt -> Anh
        let vi_id = writer.upsert_entry(
            &vi,
            "vi_en",
            "",
            "",
            "",
            "Wikipedia-Lexicon",
            "general",
            &[],
            &[],
            800_000,
        )?;
        writer.insert_sense(vi_id, "thuật ngữ", "general", &en, "Wikipedia-Lexicon", 500)?;

        imported_pairs += 1;
    }

    Ok(imported_pairs)
}

/// Parse từ điển thuật ngữ khoa học JSONL (`skypediacode/english-vietnamese-dictionary`).
pub fn import_science_jsonl(path: &Path, writer: &mut DictWriter<'_>) -> Result<usize> {
    let file = File::open(path)?;
    let reader = BufReader::with_capacity(64 * 1024, file);
    let mut imported = 0usize;

    for line_res in reader.lines() {
        let Ok(line) = line_res else { continue };
        if line.trim().is_empty() {
            continue;
        }
        let Ok(item) = serde_json::from_str::<ScienceEntry>(&line) else {
            continue;
        };
        let word = normalize_nfc(&item.word);
        let vi = normalize_nfc(&item.vi).trim_end_matches('.').to_string();
        if word.is_empty() || vi.is_empty() {
            continue;
        }

        let pos = normalize_pos(&item.pos);
        let entry_id = writer.upsert_entry(
            &word,
            "en_vi",
            "",
            &normalize_nfc(&item.ipa),
            "",
            "ScienceGlossary",
            "academic",
            &[],
            &[],
            250_000,
        )?;

        let def_text = if item.en.trim().is_empty() {
            vi.clone()
        } else {
            format!("{vi} — {}", normalize_nfc(&item.en))
        };
        let sid = writer.insert_sense(
            entry_id,
            pos,
            "academic",
            &def_text,
            "ScienceGlossary",
            80,
        )?;

        if !item.example.trim().is_empty() {
            let _ = writer.insert_example(
                entry_id,
                if sid > 0 { Some(sid) } else { None },
                &item.example,
                &vi,
                "en_vi",
                "academic",
                "ScienceGlossary",
            );
        }

        if vi.len() <= 50 && !word.contains(' ') {
            let _ = writer.insert_domain_term(
                &word,
                &vi,
                "en_vi",
                "academic",
                "Thuật ngữ khoa học",
            );
        }

        imported += 1;
    }

    Ok(imported)
}

fn parse_numbered_sense(seg: &str) -> (&'static str, String) {
    let mut rest = seg.trim();
    // Bỏ tiền tố số thứ tự như `1. `
    if let Some(dot_idx) = rest.find(". ") {
        if rest[..dot_idx].chars().all(|c| c.is_ascii_digit()) {
            rest = rest[dot_idx + 2..].trim();
        }
    }
    // Bóc `(pos)` ở đầu
    let mut pos = "khác";
    if rest.starts_with('(') {
        if let Some(close_idx) = rest.find(')') {
            let tag = &rest[1..close_idx];
            let mapped = normalize_pos(tag);
            if mapped != "khác" {
                pos = mapped;
                rest = rest[close_idx + 1..].trim();
            }
        }
    }
    (pos, normalize_nfc(rest))
}

fn is_clean_bilingual_pair(vi: &str, en: &str) -> bool {
    if vi.is_empty() || en.is_empty() || vi.len() > 70 || en.len() > 70 {
        return false;
    }
    if vi.eq_ignore_ascii_case(en) {
        return false;
    }
    let bad_prefixes = [
        "Danh sách ",
        "List of ",
        "Thể loại:",
        "Category:",
        "Bản mẫu:",
        "Template:",
        "Wikipedia:",
        "Cổng thông tin:",
        "Portal:",
        "Tập tin:",
        "File:",
    ];
    if bad_prefixes
        .iter()
        .any(|p| vi.starts_with(p) || en.starts_with(p))
    {
        return false;
    }
    // Bỏ các năm/ngày thuần số
    if vi.chars().all(|c| c.is_ascii_digit() || c == ' ')
        || en.chars().all(|c| c.is_ascii_digit() || c == ' ')
    {
        return false;
    }
    true
}
