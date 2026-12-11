use anyhow::Result;
use flate2::read::GzDecoder;
use serde::Deserialize;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

use crate::normalize::{classify_domain_hint, normalize_nfc, normalize_pos};
use crate::storage::DictWriter;

#[derive(Deserialize, Default)]
struct KaikkiEntry {
    #[serde(default)]
    word: String,
    #[serde(default)]
    lang_code: String,
    #[serde(default)]
    pos: String,
    #[serde(default)]
    sounds: Vec<KaikkiSound>,
    #[serde(default)]
    senses: Vec<KaikkiSense>,
    #[serde(default)]
    translations: Vec<KaikkiTranslation>,
    #[serde(default)]
    synonyms: Vec<KaikkiWordRef>,
    #[serde(default)]
    antonyms: Vec<KaikkiWordRef>,
}

#[derive(Deserialize, Default)]
struct KaikkiSound {
    #[serde(default)]
    ipa: String,
    #[serde(default)]
    tags: Vec<String>,
}

#[derive(Deserialize, Default)]
struct KaikkiSense {
    #[serde(default)]
    glosses: Vec<String>,
    #[serde(default)]
    raw_glosses: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    topics: Vec<String>,
    #[serde(default)]
    examples: Vec<KaikkiExample>,
    #[serde(default)]
    synonyms: Vec<KaikkiWordRef>,
    #[serde(default)]
    antonyms: Vec<KaikkiWordRef>,
}

#[derive(Deserialize, Default)]
struct KaikkiExample {
    #[serde(default)]
    text: String,
    #[serde(default)]
    english: String,
    #[serde(default)]
    translation: String,
}

#[derive(Deserialize, Default)]
struct KaikkiTranslation {
    #[serde(default)]
    lang_code: String,
    #[serde(default)]
    word: String,
    #[serde(default)]
    sense: String,
}

#[derive(Deserialize, Default)]
struct KaikkiWordRef {
    #[serde(default)]
    word: String,
}

#[derive(Clone, Copy)]
pub enum KaikkiMode {
    /// File `kaikki.org-dictionary-Vietnamese.jsonl.gz`: mọi mục từ tiếng Việt giải nghĩa bằng tiếng Anh -> vi_en
    EnWiktionaryVietnamese,
    /// File `viwiktionary/raw-wiktextract-data.jsonl.gz`: lang_code=="en" -> en_vi, lang_code=="vi" + translations en -> vi_en
    ViWiktionary,
    /// File `kaikki.org-dictionary-English.jsonl.gz`: lang_code=="en" + translations vi -> en_vi (chế độ ultra)
    EnWiktionaryEnglish,
}

pub fn import_kaikki_gz(
    path: &Path,
    mode: KaikkiMode,
    max_entries: Option<usize>,
    writer: &mut DictWriter<'_>,
) -> Result<usize> {
    let file = File::open(path)?;
    let gz = GzDecoder::new(BufReader::with_capacity(128 * 1024, file));
    let mut reader = BufReader::with_capacity(128 * 1024, gz);

    let mut line = String::new();
    let mut imported = 0usize;

    loop {
        line.clear();
        let n = reader.read_line(&mut line)?;
        if n == 0 {
            break;
        }
        if let Some(limit) = max_entries {
            if imported >= limit {
                break;
            }
        }

        let entry: KaikkiEntry = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(_) => continue,
        };

        let word = normalize_nfc(&entry.word);
        if word.is_empty() || word.len() > 140 {
            continue;
        }

        match mode {
            KaikkiMode::EnWiktionaryVietnamese => {
                if entry.lang_code != "vi" {
                    continue;
                }
                if ingest_senses_entry(&entry, "vi_en", "Wiktionary-EN", writer)? {
                    imported += 1;
                }
            }
            KaikkiMode::ViWiktionary => {
                if entry.lang_code == "en" {
                    if ingest_senses_entry(&entry, "en_vi", "Wiktionary-VI", writer)? {
                        imported += 1;
                    }
                } else if entry.lang_code == "vi" {
                    if ingest_vi_translations(&entry, "Wiktionary-VI", writer)? {
                        imported += 1;
                    }
                }
            }
            KaikkiMode::EnWiktionaryEnglish => {
                if entry.lang_code != "en" {
                    continue;
                }
                if ingest_en_to_vi_translations(&entry, "Wiktionary-EN", writer)? {
                    imported += 1;
                }
            }
        }
    }

    Ok(imported)
}

fn collect_ipas(sounds: &[KaikkiSound]) -> (String, String, String) {
    let mut uk = String::new();
    let mut us = String::new();
    let mut vi = String::new();
    for s in sounds {
        let ipa = s.ipa.trim();
        if ipa.is_empty() {
            continue;
        }
        let tags_joined = s.tags.join(",").to_lowercase();
        if tags_joined.contains("uk") || tags_joined.contains("received") {
            if uk.is_empty() {
                uk = ipa.to_string();
            }
        } else if tags_joined.contains("us") || tags_joined.contains("general-american") {
            if us.is_empty() {
                us = ipa.to_string();
            }
        } else if tags_joined.contains("hà-nội") || tags_joined.contains("sài-gòn") || tags_joined.contains("huế") {
            if vi.is_empty() {
                vi = ipa.to_string();
            }
        } else if uk.is_empty() && vi.is_empty() {
            uk = ipa.to_string();
        }
    }
    (uk, us, vi)
}

fn collect_syn_ant(entry: &KaikkiEntry) -> (Vec<String>, Vec<String>) {
    let mut syns: Vec<String> = entry.synonyms.iter().map(|s| s.word.clone()).collect();
    let mut ants: Vec<String> = entry.antonyms.iter().map(|a| a.word.clone()).collect();
    for s in &entry.senses {
        for syn in &s.synonyms {
            syns.push(syn.word.clone());
        }
        for ant in &s.antonyms {
            ants.push(ant.word.clone());
        }
    }
    (syns, ants)
}

fn ingest_senses_entry(
    entry: &KaikkiEntry,
    direction: &str,
    source_name: &str,
    writer: &mut DictWriter<'_>,
) -> Result<bool> {
    let mut has_valid_sense = false;
    let mut primary_domain = "general";

    for s in &entry.senses {
        let gloss_list = if !s.glosses.is_empty() {
            &s.glosses
        } else {
            &s.raw_glosses
        };
        if !gloss_list.is_empty() {
            has_valid_sense = true;
            let hint = format!("{} {}", s.topics.join(" "), s.tags.join(" "));
            let d = classify_domain_hint(&hint);
            if d != "general" && primary_domain == "general" {
                primary_domain = d;
            }
        }
    }
    if !has_valid_sense {
        return Ok(false);
    }

    let (mut ipa_uk, ipa_us, mut ipa_vi) = collect_ipas(&entry.sounds);
    if direction == "vi_en" && ipa_vi.is_empty() && !ipa_uk.is_empty() {
        ipa_vi = std::mem::take(&mut ipa_uk);
    }
    let (syns, ants) = collect_syn_ant(entry);
    let pos = normalize_pos(&entry.pos);

    let entry_id = writer.upsert_entry(
        &entry.word,
        direction,
        if direction == "en_vi" { &ipa_uk } else { "" },
        if direction == "en_vi" { &ipa_us } else { "" },
        if direction == "vi_en" { &ipa_vi } else { "" },
        source_name,
        primary_domain,
        &syns,
        &ants,
        300_000,
    )?;

    let mut sort_order = 100i64;
    for s in &entry.senses {
        let gloss_list = if !s.glosses.is_empty() {
            &s.glosses
        } else {
            &s.raw_glosses
        };
        let hint = format!("{} {}", s.topics.join(" "), s.tags.join(" "));
        let dom = classify_domain_hint(&hint);
        for g in gloss_list.iter().take(3) {
            let clean = normalize_nfc(g);
            if clean.is_empty() || clean.starts_with("form-of") {
                continue;
            }
            let sid = writer.insert_sense(entry_id, pos, dom, &clean, source_name, sort_order)?;
            sort_order += 1;
            if dom != "general" && clean.len() <= 55 && !entry.word.contains(' ') {
                let first_piece = clean.split(&[',', ';'][..]).next().unwrap_or("").trim();
                if !first_piece.is_empty() {
                    let _ = writer.insert_domain_term(
                        &entry.word,
                        first_piece,
                        direction,
                        dom,
                        &format!("Trích từ {source_name}"),
                    );
                }
            }
            for ex in s.examples.iter().take(2) {
                let tgt = if !ex.english.is_empty() {
                    &ex.english
                } else {
                    &ex.translation
                };
                if !ex.text.is_empty() && !tgt.is_empty() {
                    let _ = writer.insert_example(
                        entry_id,
                        if sid > 0 { Some(sid) } else { None },
                        &ex.text,
                        tgt,
                        direction,
                        dom,
                        source_name,
                    );
                }
            }
        }
    }

    Ok(true)
}

fn ingest_vi_translations(
    entry: &KaikkiEntry,
    source_name: &str,
    writer: &mut DictWriter<'_>,
) -> Result<bool> {
    let en_trans: Vec<&KaikkiTranslation> = entry
        .translations
        .iter()
        .filter(|t| t.lang_code == "en" && !t.word.trim().is_empty())
        .collect();
    if en_trans.is_empty() {
        return Ok(false);
    }

    let (_, _, ipa_vi) = collect_ipas(&entry.sounds);
    let (syns, ants) = collect_syn_ant(entry);
    let pos = normalize_pos(&entry.pos);

    let entry_id = writer.upsert_entry(
        &entry.word,
        "vi_en",
        "",
        "",
        &ipa_vi,
        source_name,
        "general",
        &syns,
        &ants,
        350_000,
    )?;

    let mut sort_order = 200i64;
    for t in en_trans.iter().take(8) {
        let def = if t.sense.trim().is_empty() {
            normalize_nfc(&t.word)
        } else {
            format!("{} ({})", normalize_nfc(&t.word), normalize_nfc(&t.sense))
        };
        let _ = writer.insert_sense(entry_id, pos, "general", &def, source_name, sort_order)?;
        sort_order += 1;
    }

    // Lấy thêm ví dụ tiếng Việt nếu có bản dịch
    for s in &entry.senses {
        for ex in s.examples.iter().take(2) {
            let tgt = if !ex.english.is_empty() {
                &ex.english
            } else {
                &ex.translation
            };
            if !ex.text.is_empty() && !tgt.is_empty() {
                let _ = writer.insert_example(
                    entry_id,
                    None,
                    &ex.text,
                    tgt,
                    "vi_en",
                    "general",
                    source_name,
                );
            }
        }
    }

    Ok(true)
}

fn ingest_en_to_vi_translations(
    entry: &KaikkiEntry,
    source_name: &str,
    writer: &mut DictWriter<'_>,
) -> Result<bool> {
    let vi_trans: Vec<&KaikkiTranslation> = entry
        .translations
        .iter()
        .filter(|t| t.lang_code == "vi" && !t.word.trim().is_empty())
        .collect();

    let (ipa_uk, ipa_us, _) = collect_ipas(&entry.sounds);
    if vi_trans.is_empty() && ipa_uk.is_empty() && ipa_us.is_empty() {
        return Ok(false);
    }

    let (syns, ants) = collect_syn_ant(entry);
    let pos = normalize_pos(&entry.pos);

    let entry_id = writer.upsert_entry(
        &entry.word,
        "en_vi",
        &ipa_uk,
        &ipa_us,
        "",
        source_name,
        "general",
        &syns,
        &ants,
        250_000,
    )?;

    let mut sort_order = 300i64;
    for t in vi_trans.iter().take(8) {
        let def = if t.sense.trim().is_empty() {
            normalize_nfc(&t.word)
        } else {
            format!("{} ({})", normalize_nfc(&t.word), normalize_nfc(&t.sense))
        };
        let _ = writer.insert_sense(entry_id, pos, "general", &def, source_name, sort_order)?;
        sort_order += 1;
    }

    Ok(!vi_trans.is_empty())
}
