use anyhow::Result;
use rusqlite::{params, Connection};
use serde::Deserialize;
use std::collections::HashSet;
use strsim::jaro_winkler;

use crate::lang::{resolve_direction, strip_vietnamese_diacritics};
use crate::models::{
    ContextNuanceItem, DictionaryStats, Direction, DirectionMode, EntryDetail, ExampleItem,
    OnlineEnrichment, SearchHit, SearchResponse, SenseItem,
};

pub fn get_stats(conn: &Connection) -> Result<DictionaryStats> {
    let get_i64 = |key: &str| -> i64 {
        conn.query_row("SELECT value FROM meta WHERE key = ?1", params![key], |r| {
            r.get::<_, String>(0)
        })
        .ok()
        .and_then(|v| v.parse::<i64>().ok())
        .unwrap_or(0)
    };
    let get_str = |key: &str| -> String {
        conn.query_row("SELECT value FROM meta WHERE key = ?1", params![key], |r| {
            r.get::<_, String>(0)
        })
        .unwrap_or_default()
    };

    let sources_raw = get_str("sources_json");
    let sources: Vec<String> = serde_json::from_str(&sources_raw).unwrap_or_default();

    Ok(DictionaryStats {
        entry_count: get_i64("entry_count"),
        en_vi_count: get_i64("en_vi_count"),
        vi_en_count: get_i64("vi_en_count"),
        sense_count: get_i64("sense_count"),
        example_count: get_i64("example_count"),
        domain_term_count: get_i64("domain_term_count"),
        sources,
        profile: get_str("profile"),
        version: get_str("version"),
    })
}

pub fn search_entries(
    conn: &Connection,
    query: &str,
    mode: DirectionMode,
    domain_filter: Option<&str>,
    limit: usize,
) -> Result<SearchResponse> {
    let trimmed = query.trim();
    if trimmed.is_empty() {
        return Ok(SearchResponse {
            detected_direction: "en_vi".to_string(),
            hits: Vec::new(),
        });
    }

    let limit = limit.clamp(1, 50);
    let detected = resolve_direction(trimmed, mode, Some(conn));
    let lower = trimmed.to_lowercase();
    let ascii = strip_vietnamese_diacritics(&lower);
    let domain_opt = domain_filter.filter(|d| !d.is_empty() && *d != "all");

    let mut hits: Vec<SearchHit> = Vec::with_capacity(limit);
    let mut seen_ids: HashSet<i64> = HashSet::new();

    let directions_to_query: Vec<&str> = match mode {
        DirectionMode::EnVi => vec!["en_vi"],
        DirectionMode::ViEn => vec!["vi_en"],
        DirectionMode::Auto => {
            if detected == Direction::EnVi {
                vec!["en_vi", "vi_en"]
            } else {
                vec!["vi_en", "en_vi"]
            }
        }
    };

    // 1. Khớp chính xác (có dấu & không dấu)
    for dir in &directions_to_query {
        if hits.len() >= limit {
            break;
        }
        collect_hits_sql(
            conn,
            "SELECT e.id, e.word, e.direction, e.ipa_uk, e.ipa_us, e.ipa_vi, e.sources, e.domains,
                    COALESCE((SELECT s.definition FROM senses s WHERE s.entry_id = e.id ORDER BY s.sort_order ASC, s.id ASC LIMIT 1), '') AS preview
             FROM entries e
             WHERE e.direction = ?1 AND (e.word_lower = ?2 OR e.word_ascii = ?3)
             ORDER BY CASE WHEN e.word_lower = ?2 THEN 0 ELSE 1 END, e.frequency_rank ASC
             LIMIT ?4",
            params![dir, lower, ascii, (limit - hits.len()) as i64],
            "exact",
            domain_opt,
            &mut seen_ids,
            &mut hits,
        )?;
    }

    // 2. Khớp tiền tố (chỉ ưu tiên chiều detected trước)
    for dir in &directions_to_query {
        if hits.len() >= limit {
            break;
        }
        let like_lower = format!("{}%", escape_like(&lower));
        let like_ascii = format!("{}%", escape_like(&ascii));
        collect_hits_sql(
            conn,
            "SELECT e.id, e.word, e.direction, e.ipa_uk, e.ipa_us, e.ipa_vi, e.sources, e.domains,
                    COALESCE((SELECT s.definition FROM senses s WHERE s.entry_id = e.id ORDER BY s.sort_order ASC, s.id ASC LIMIT 1), '') AS preview
             FROM entries e
             WHERE e.direction = ?1 AND (e.word_lower LIKE ?2 ESCAPE '\\' OR e.word_ascii LIKE ?3 ESCAPE '\\')
             ORDER BY length(e.word) ASC, e.frequency_rank ASC
             LIMIT ?4",
            params![dir, like_lower, like_ascii, ((limit - hits.len()) * 2).min(40) as i64],
            "prefix",
            domain_opt,
            &mut seen_ids,
            &mut hits,
        )?;
    }

    // 3. FTS5 tìm kiếm cụm từ / bên trong
    if hits.len() < limit && ascii.len() >= 2 {
        let fts_tokens: Vec<String> = ascii
            .split_whitespace()
            .filter(|t| t.chars().all(|c| c.is_alphanumeric()))
            .map(|t| format!("\"{t}\"*"))
            .collect();
        if !fts_tokens.is_empty() {
            let fts_query = fts_tokens.join(" ");
            let dir_filter_sql = match mode {
                DirectionMode::EnVi => "AND e.direction = 'en_vi'",
                DirectionMode::ViEn => "AND e.direction = 'vi_en'",
                DirectionMode::Auto => "",
            };
            let sql = format!(
                "SELECT e.id, e.word, e.direction, e.ipa_uk, e.ipa_us, e.ipa_vi, e.sources, e.domains,
                        COALESCE((SELECT s.definition FROM senses s WHERE s.entry_id = e.id ORDER BY s.sort_order ASC, s.id ASC LIMIT 1), '') AS preview
                 FROM entries_fts f
                 JOIN entries e ON e.id = f.rowid
                 WHERE entries_fts MATCH ?1 {dir_filter_sql}
                 LIMIT ?2"
            );
            let _ = collect_hits_sql(
                conn,
                &sql,
                params![fts_query, ((limit - hits.len()) * 2).min(30) as i64],
                "fts",
                domain_opt,
                &mut seen_ids,
                &mut hits,
            );
        }
    }

    // 4. Fuzzy fallback khi người dùng gõ sai chính tả nhẹ (vd "dictonary", "trien khia")
    if hits.len() < 5 && ascii.len() >= 3 {
        if let Some(first_ch) = ascii.chars().next() {
            let prefix_1 = format!("{first_ch}%");
            let mut stmt = conn.prepare(
                "SELECT e.id, e.word, e.word_ascii, e.direction, e.ipa_uk, e.ipa_us, e.ipa_vi, e.sources, e.domains,
                        COALESCE((SELECT s.definition FROM senses s WHERE s.entry_id = e.id ORDER BY s.sort_order ASC, s.id ASC LIMIT 1), '') AS preview
                 FROM entries e
                 WHERE e.direction = ?1 AND e.word_ascii LIKE ?2
                   AND length(e.word_ascii) BETWEEN ?3 AND ?4
                 LIMIT 300",
            )?;
            let min_len = (ascii.len() as i64 - 2).max(2);
            let max_len = (ascii.len() as i64) + 3;
            let mut scored: Vec<(f64, SearchHit)> = Vec::new();
            let rows = stmt.query_map(
                params![detected.as_str(), prefix_1, min_len, max_len],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                        r.get::<_, String>(6)?,
                        r.get::<_, String>(7)?,
                        r.get::<_, String>(8)?,
                        r.get::<_, String>(9)?,
                    ))
                },
            )?;
            for row in rows.flatten() {
                let (id, word, w_ascii, dir, uk, us, vi, srcs, doms, preview) = row;
                if seen_ids.contains(&id) {
                    continue;
                }
                let sim = jaro_winkler(&ascii, &w_ascii);
                if sim >= 0.78 {
                    let ipa = pick_ipa(&dir, &uk, &us, &vi);
                    scored.push((
                        sim,
                        SearchHit {
                            id,
                            word,
                            direction: dir,
                            ipa,
                            preview,
                            sources: split_csv(&srcs),
                            domains: split_domains(&doms),
                            match_kind: "fuzzy".to_string(),
                        },
                    ));
                }
            }
            scored.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
            for (_, hit) in scored.into_iter().take(limit - hits.len()) {
                seen_ids.insert(hit.id);
                hits.push(hit);
            }
        }
    }

    hits.truncate(limit);

    Ok(SearchResponse {
        detected_direction: detected.as_str().to_string(),
        hits,
    })
}

fn collect_hits_sql<P: rusqlite::Params>(
    conn: &Connection,
    sql: &str,
    params: P,
    match_kind: &str,
    domain_filter: Option<&str>,
    seen_ids: &mut HashSet<i64>,
    out: &mut Vec<SearchHit>,
) -> Result<()> {
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map(params, |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, String>(4)?,
            r.get::<_, String>(5)?,
            r.get::<_, String>(6)?,
            r.get::<_, String>(7)?,
            r.get::<_, String>(8)?,
        ))
    })?;

    for row in rows.flatten() {
        let (id, word, dir, uk, us, vi, srcs, doms, preview) = row;
        if seen_ids.contains(&id) {
            continue;
        }
        let dom_list = split_domains(&doms);
        if let Some(df) = domain_filter {
            if !dom_list.iter().any(|d| d == df) {
                continue;
            }
        }
        seen_ids.insert(id);
        out.push(SearchHit {
            id,
            word,
            direction: dir.clone(),
            ipa: pick_ipa(&dir, &uk, &us, &vi),
            preview,
            sources: split_csv(&srcs),
            domains: dom_list,
            match_kind: match_kind.to_string(),
        });
    }
    Ok(())
}

pub fn get_entry_detail(
    dict_conn: &Connection,
    user_conn: &Connection,
    entry_id: i64,
) -> Result<EntryDetail> {
    let (word, direction, ipa_uk, ipa_us, ipa_vi, sources_raw, domains_raw, syn_raw, ant_raw): (
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
    ) = dict_conn.query_row(
        "SELECT word, direction, ipa_uk, ipa_us, ipa_vi, sources, domains, synonyms, antonyms FROM entries WHERE id = ?1",
        params![entry_id],
        |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                r.get(7)?,
                r.get(8)?,
            ))
        },
    )?;

    let mut senses = Vec::new();
    {
        let mut stmt = dict_conn.prepare(
            "SELECT id, pos, domain, definition, source FROM senses WHERE entry_id = ?1 ORDER BY sort_order ASC, id ASC LIMIT 80",
        )?;
        let rows = stmt.query_map(params![entry_id], |r| {
            Ok(SenseItem {
                id: r.get(0)?,
                pos: r.get(1)?,
                domain: r.get(2)?,
                definition: r.get(3)?,
                source: r.get(4)?,
            })
        })?;
        for s in rows.flatten() {
            senses.push(s);
        }
    }

    let mut examples = Vec::new();
    {
        let mut stmt = dict_conn.prepare(
            "SELECT id, source_text, target_text, direction, domain, source FROM examples WHERE entry_id = ?1 LIMIT 20",
        )?;
        let rows = stmt.query_map(params![entry_id], |r| {
            Ok(ExampleItem {
                id: r.get(0)?,
                source_text: r.get(1)?,
                target_text: r.get(2)?,
                direction: r.get(3)?,
                domain: r.get(4)?,
                source: r.get(5)?,
            })
        })?;
        for ex in rows.flatten() {
            examples.push(ex);
        }
    }

    // Nếu số ví dụ trực tiếp < 4, tìm thêm câu ví dụ có chứa từ khóa qua examples_fts
    if examples.len() < 4 && !word.contains('"') && word.len() >= 2 {
        let mut seen_ex_id: HashSet<i64> = examples.iter().map(|e| e.id).collect();
        let fts_word = format!("\"{}\"", word.replace('"', ""));
        if let Ok(mut stmt) = dict_conn.prepare(
            "SELECT ex.id, ex.source_text, ex.target_text, ex.direction, ex.domain, ex.source
             FROM examples_fts f
             JOIN examples ex ON ex.id = f.rowid
             WHERE examples_fts MATCH ?1 AND ex.direction = ?2
             LIMIT 6",
        ) {
            if let Ok(rows) = stmt.query_map(params![fts_word, direction], |r| {
                Ok(ExampleItem {
                    id: r.get(0)?,
                    source_text: r.get(1)?,
                    target_text: r.get(2)?,
                    direction: r.get(3)?,
                    domain: r.get(4)?,
                    source: r.get(5)?,
                })
            }) {
                for ex in rows.flatten() {
                    if !seen_ex_id.contains(&ex.id) {
                        seen_ex_id.insert(ex.id);
                        examples.push(ex);
                    }
                }
            }
        }
    }

    let mut context_nuances = Vec::new();
    {
        let word_lower = word.to_lowercase();
        let mut stmt = dict_conn.prepare(
            "SELECT domain, target_term, note FROM domain_terms WHERE direction = ?1 AND source_lower = ?2 ORDER BY domain ASC",
        )?;
        let rows = stmt.query_map(params![direction, word_lower], |r| {
            Ok(ContextNuanceItem {
                domain: r.get(0)?,
                target_term: r.get(1)?,
                note: r.get(2)?,
            })
        })?;
        for n in rows.flatten() {
            context_nuances.push(n);
        }
    }

    let is_bookmarked: bool = user_conn
        .query_row(
            "SELECT EXISTS(SELECT 1 FROM bookmarks WHERE word = ?1 AND direction = ?2)",
            params![word, direction],
            |r| r.get(0),
        )
        .unwrap_or(false);

    Ok(EntryDetail {
        id: entry_id,
        word,
        direction,
        ipa_uk,
        ipa_us,
        ipa_vi,
        sources: split_csv(&sources_raw),
        domains: split_domains(&domains_raw),
        synonyms: split_csv(&syn_raw),
        antonyms: split_csv(&ant_raw),
        senses,
        examples,
        context_nuances,
        is_bookmarked,
    })
}

#[derive(Deserialize)]
struct FreeDictEntry {
    #[serde(default)]
    phonetics: Vec<FreeDictPhonetic>,
    #[serde(default)]
    meanings: Vec<FreeDictMeaning>,
}

#[derive(Deserialize)]
struct FreeDictPhonetic {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    audio: Option<String>,
}

#[derive(Deserialize)]
struct FreeDictMeaning {
    #[serde(rename = "partOfSpeech", default)]
    part_of_speech: String,
    #[serde(default)]
    definitions: Vec<FreeDictDef>,
}

#[derive(Deserialize)]
struct FreeDictDef {
    #[serde(default)]
    definition: String,
}

#[derive(Deserialize)]
struct DatamuseWord {
    word: String,
}

pub async fn enrich_entry_online(
    client: &reqwest::Client,
    word: &str,
    direction: &str,
) -> Result<OnlineEnrichment> {
    if direction != "en_vi" {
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

    let clean = word.trim();
    if clean.is_empty() || clean.len() > 64 {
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

    let encoded = urlencoding::encode(clean);
    let dict_url = format!("https://api.dictionaryapi.dev/api/v2/entries/en/{encoded}");
    let syn_url = format!("https://api.datamuse.com/words?rel_syn={encoded}&max=8");
    let ant_url = format!("https://api.datamuse.com/words?rel_ant={encoded}&max=6");

    let (dict_res, syn_res, ant_res) = tokio::join!(
        client.get(&dict_url).timeout(std::time::Duration::from_secs(5)).send(),
        client.get(&syn_url).timeout(std::time::Duration::from_secs(4)).send(),
        client.get(&ant_url).timeout(std::time::Duration::from_secs(4)).send()
    );

    let mut ipa_uk: Option<String> = None;
    let mut ipa_us: Option<String> = None;
    let mut audio_uk_url: Option<String> = None;
    let mut audio_us_url: Option<String> = None;
    let mut extra_english_defs: Vec<String> = Vec::new();

    if let Ok(resp) = dict_res {
        if resp.status().is_success() {
            if let Ok(entries) = resp.json::<Vec<FreeDictEntry>>().await {
                if let Some(first) = entries.first() {
                    for p in &first.phonetics {
                        let audio = p.audio.as_deref().unwrap_or("").trim();
                        let txt = p.text.as_deref().unwrap_or("").trim();
                        if !audio.is_empty() {
                            if audio.contains("-uk") && audio_uk_url.is_none() {
                                audio_uk_url = Some(audio.to_string());
                                if !txt.is_empty() {
                                    ipa_uk = Some(txt.to_string());
                                }
                            } else if audio.contains("-us") && audio_us_url.is_none() {
                                audio_us_url = Some(audio.to_string());
                                if !txt.is_empty() {
                                    ipa_us = Some(txt.to_string());
                                }
                            } else if audio_us_url.is_none() {
                                audio_us_url = Some(audio.to_string());
                            }
                        } else if !txt.is_empty() && ipa_us.is_none() {
                            ipa_us = Some(txt.to_string());
                        }
                    }
                    for m in &first.meanings {
                        for d in m.definitions.iter().take(2) {
                            if !d.definition.is_empty() {
                                extra_english_defs.push(format!("[{}] {}", m.part_of_speech, d.definition));
                            }
                            if extra_english_defs.len() >= 4 {
                                break;
                            }
                        }
                        if extra_english_defs.len() >= 4 {
                            break;
                        }
                    }
                }
            }
        }
    }

    let mut extra_synonyms = Vec::new();
    if let Ok(resp) = syn_res {
        if let Ok(items) = resp.json::<Vec<DatamuseWord>>().await {
            extra_synonyms = items.into_iter().map(|w| w.word).collect();
        }
    }

    let mut extra_antonyms = Vec::new();
    if let Ok(resp) = ant_res {
        if let Ok(items) = resp.json::<Vec<DatamuseWord>>().await {
            extra_antonyms = items.into_iter().map(|w| w.word).collect();
        }
    }

    Ok(OnlineEnrichment {
        ipa_uk,
        ipa_us,
        audio_uk_url,
        audio_us_url,
        extra_synonyms,
        extra_antonyms,
        extra_english_defs,
    })
}

fn pick_ipa(dir: &str, uk: &str, us: &str, vi: &str) -> String {
    if dir == "vi_en" {
        vi.to_string()
    } else if !us.is_empty() {
        us.to_string()
    } else {
        uk.to_string()
    }
}

fn split_csv(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn split_domains(raw: &str) -> Vec<String> {
    raw.split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s != "general")
        .collect()
}

fn escape_like(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_user_db;

    fn setup_mock_dict_db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            r#"
            CREATE TABLE entries (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                word TEXT NOT NULL,
                word_lower TEXT NOT NULL,
                word_ascii TEXT NOT NULL,
                direction TEXT NOT NULL,
                ipa_uk TEXT NOT NULL DEFAULT '',
                ipa_us TEXT NOT NULL DEFAULT '',
                ipa_vi TEXT NOT NULL DEFAULT '',
                sources TEXT NOT NULL DEFAULT '',
                domains TEXT NOT NULL DEFAULT '',
                synonyms TEXT NOT NULL DEFAULT '',
                antonyms TEXT NOT NULL DEFAULT '',
                frequency_rank INTEGER NOT NULL DEFAULT 999999
            );
            CREATE TABLE senses (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                entry_id INTEGER NOT NULL,
                pos TEXT NOT NULL DEFAULT '',
                domain TEXT NOT NULL DEFAULT 'general',
                definition TEXT NOT NULL,
                source TEXT NOT NULL,
                sort_order INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE examples (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                entry_id INTEGER NOT NULL,
                sense_id INTEGER,
                source_text TEXT NOT NULL,
                target_text TEXT NOT NULL,
                direction TEXT NOT NULL,
                domain TEXT NOT NULL DEFAULT 'general',
                source TEXT NOT NULL
            );
            CREATE TABLE domain_terms (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                source_term TEXT NOT NULL,
                source_lower TEXT NOT NULL,
                target_term TEXT NOT NULL,
                direction TEXT NOT NULL,
                domain TEXT NOT NULL,
                note TEXT NOT NULL DEFAULT ''
            );
            CREATE VIRTUAL TABLE entries_fts USING fts5(
                word, word_ascii, preview, content='', tokenize='unicode61 remove_diacritics 2'
            );
            CREATE VIRTUAL TABLE examples_fts USING fts5(
                source_text, target_text, content='', tokenize='unicode61 remove_diacritics 2'
            );

            INSERT INTO entries (id, word, word_lower, word_ascii, direction, ipa_uk, ipa_us, sources, domains, synonyms)
            VALUES
              (1, 'bank', 'bank', 'bank', 'en_vi', '/bæŋk/', '/bæŋk/', 'FVDP-AnhViet', 'finance,casual', 'shore,institution'),
              (2, 'dictionary', 'dictionary', 'dictionary', 'en_vi', '/ˈdɪk.ʃən.ri/', '/ˈdɪk.ʃən.er.i/', 'FVDP-AnhViet', 'general', 'lexicon'),
              (3, 'ngân hàng', 'ngân hàng', 'ngan hang', 'vi_en', '', '', 'FVDP-VietAnh', 'finance', '');

            INSERT INTO senses (entry_id, pos, domain, definition, source, sort_order)
            VALUES
              (1, 'danh từ', 'finance', 'ngân hàng', 'FVDP-AnhViet', 0),
              (1, 'danh từ', 'casual', 'bờ sông', 'FVDP-AnhViet', 1),
              (2, 'danh từ', 'general', 'từ điển', 'FVDP-AnhViet', 0),
              (3, 'danh từ', 'finance', 'bank', 'FVDP-VietAnh', 0);

            INSERT INTO examples (id, entry_id, source_text, target_text, direction, domain, source)
            VALUES
              (1, 1, 'I went to the bank.', 'Tôi đã đến ngân hàng.', 'en_vi', 'finance', 'ContextLexicon');

            INSERT INTO domain_terms (source_term, source_lower, target_term, direction, domain, note)
            VALUES
              ('bank', 'bank', 'ngân hàng', 'en_vi', 'finance', 'Tổ chức tài chính'),
              ('bank', 'bank', 'bờ sông', 'en_vi', 'casual', 'Bờ đất cạnh sông');

            INSERT INTO entries_fts(rowid, word, word_ascii, preview)
            VALUES
              (1, 'bank', 'bank', 'ngân hàng'),
              (2, 'dictionary', 'dictionary', 'từ điển'),
              (3, 'ngân hàng', 'ngan hang', 'bank');

            INSERT INTO examples_fts(rowid, source_text, target_text)
            VALUES (1, 'I went to the bank.', 'Tôi đã đến ngân hàng.');
            "#,
        )
        .unwrap();
        conn
    }

    #[test]
    fn test_search_exact_ascii_and_fuzzy() {
        let conn = setup_mock_dict_db();

        // Exact EN -> VI
        let res1 = search_entries(&conn, "bank", DirectionMode::Auto, None, 10).unwrap();
        assert_eq!(res1.hits[0].word, "bank");
        assert_eq!(res1.hits[0].match_kind, "exact");

        // Không dấu VI -> EN ("ngan hang" -> "ngân hàng")
        let res2 = search_entries(&conn, "ngan hang", DirectionMode::Auto, None, 10).unwrap();
        assert_eq!(res2.detected_direction, "vi_en");
        assert_eq!(res2.hits[0].word, "ngân hàng");

        // Fuzzy sửa lỗi chính tả ("dictonary" -> "dictionary")
        let res3 = search_entries(&conn, "dictonary", DirectionMode::EnVi, None, 10).unwrap();
        assert!(res3.hits.iter().any(|h| h.word == "dictionary" && h.match_kind == "fuzzy"));

        // Chi tiết mục từ + sắc thái ngữ cảnh
        let tmp_user = std::env::temp_dir().join("dickmyvocab_test_user.db");
        let _ = std::fs::remove_file(&tmp_user);
        let user_conn = init_user_db(&tmp_user).unwrap();
        let detail = get_entry_detail(&conn, &user_conn, 1).unwrap();
        assert_eq!(detail.senses.len(), 2);
        assert_eq!(detail.examples.len(), 1);
        assert_eq!(detail.context_nuances.len(), 2);
        drop(user_conn);
        let _ = std::fs::remove_file(&tmp_user);
    }
}
