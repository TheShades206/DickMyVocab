use anyhow::Result;
use rusqlite::{params, Connection};

use crate::normalize::{normalize_nfc, strip_vietnamese_diacritics};

/// Bộ đệm ghi dữ liệu vào SQLite theo batch transaction để giữ RAM thấp và tốc độ cao.
pub struct DictWriter<'a> {
    conn: &'a Connection,
    pub entries_inserted: usize,
    pub senses_inserted: usize,
    pub examples_inserted: usize,
    pub domain_terms_inserted: usize,
}

impl<'a> DictWriter<'a> {
    pub fn new(conn: &'a Connection) -> Self {
        Self {
            conn,
            entries_inserted: 0,
            senses_inserted: 0,
            examples_inserted: 0,
            domain_terms_inserted: 0,
        }
    }

    /// Chèn hoặc hợp nhất một mục từ vào bảng `entries` và trả về `entry_id`.
    #[allow(clippy::too_many_arguments)]
    pub fn upsert_entry(
        &mut self,
        word: &str,
        direction: &str,
        ipa_uk: &str,
        ipa_us: &str,
        ipa_vi: &str,
        source: &str,
        domain: &str,
        synonyms: &[String],
        antonyms: &[String],
        freq_rank: i64,
    ) -> Result<i64> {
        let word_nfc = normalize_nfc(word);
        let word_lower = word_nfc.to_lowercase();
        let word_ascii = strip_vietnamese_diacritics(&word_lower);
        let syn_joined = join_unique("", synonyms);
        let ant_joined = join_unique("", antonyms);

        let mut stmt = self.conn.prepare_cached(
            r#"
            INSERT INTO entries (
                word, word_lower, word_ascii, direction,
                ipa_uk, ipa_us, ipa_vi, sources, domains,
                synonyms, antonyms, frequency_rank
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            ON CONFLICT(word_lower, direction) DO UPDATE SET
                ipa_uk = CASE WHEN entries.ipa_uk = '' THEN excluded.ipa_uk ELSE entries.ipa_uk END,
                ipa_us = CASE WHEN entries.ipa_us = '' THEN excluded.ipa_us ELSE entries.ipa_us END,
                ipa_vi = CASE WHEN entries.ipa_vi = '' THEN excluded.ipa_vi ELSE entries.ipa_vi END,
                sources = CASE
                    WHEN instr(entries.sources, excluded.sources) > 0 THEN entries.sources
                    WHEN entries.sources = '' THEN excluded.sources
                    ELSE entries.sources || ',' || excluded.sources
                END,
                domains = CASE
                    WHEN excluded.domains = '' OR excluded.domains = 'general' THEN entries.domains
                    WHEN entries.domains = '' OR entries.domains = 'general' THEN excluded.domains
                    WHEN instr(entries.domains, excluded.domains) > 0 THEN entries.domains
                    ELSE entries.domains || ',' || excluded.domains
                END,
                synonyms = CASE
                    WHEN excluded.synonyms = '' THEN entries.synonyms
                    WHEN entries.synonyms = '' THEN excluded.synonyms
                    ELSE entries.synonyms || ', ' || excluded.synonyms
                END,
                antonyms = CASE
                    WHEN excluded.antonyms = '' THEN entries.antonyms
                    WHEN entries.antonyms = '' THEN excluded.antonyms
                    ELSE entries.antonyms || ', ' || excluded.antonyms
                END,
                frequency_rank = MIN(entries.frequency_rank, excluded.frequency_rank)
            RETURNING id
            "#,
        )?;

        let id: i64 = stmt.query_row(
            params![
                word_nfc,
                word_lower,
                word_ascii,
                direction,
                ipa_uk,
                ipa_us,
                ipa_vi,
                source,
                domain,
                syn_joined,
                ant_joined,
                freq_rank
            ],
            |row| row.get(0),
        )?;

        self.entries_inserted += 1;
        Ok(id)
    }

    pub fn insert_sense(
        &mut self,
        entry_id: i64,
        pos: &str,
        domain: &str,
        definition: &str,
        source: &str,
        sort_order: i64,
    ) -> Result<i64> {
        let def_clean = normalize_nfc(definition);
        if def_clean.is_empty() {
            return Ok(0);
        }
        let mut stmt = self.conn.prepare_cached(
            "INSERT INTO senses (entry_id, pos, domain, definition, source, sort_order) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        stmt.execute(params![entry_id, pos, domain, def_clean, source, sort_order])?;
        self.senses_inserted += 1;
        Ok(self.conn.last_insert_rowid())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn insert_example(
        &mut self,
        entry_id: i64,
        sense_id: Option<i64>,
        source_text: &str,
        target_text: &str,
        direction: &str,
        domain: &str,
        source: &str,
    ) -> Result<()> {
        let src_clean = normalize_nfc(source_text);
        let tgt_clean = normalize_nfc(target_text);
        if src_clean.is_empty() || tgt_clean.is_empty() {
            return Ok(());
        }
        let mut stmt = self.conn.prepare_cached(
            "INSERT INTO examples (entry_id, sense_id, source_text, target_text, direction, domain, source) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )?;
        stmt.execute(params![
            entry_id,
            sense_id,
            src_clean,
            tgt_clean,
            direction,
            domain,
            source
        ])?;
        self.examples_inserted += 1;
        Ok(())
    }

    pub fn insert_domain_term(
        &mut self,
        source_term: &str,
        target_term: &str,
        direction: &str,
        domain: &str,
        note: &str,
    ) -> Result<()> {
        let src = normalize_nfc(source_term);
        let tgt = normalize_nfc(target_term);
        if src.is_empty() || tgt.is_empty() || domain == "general" {
            return Ok(());
        }
        let src_lower = src.to_lowercase();
        let mut stmt = self.conn.prepare_cached(
            "INSERT OR IGNORE INTO domain_terms (source_term, source_lower, target_term, direction, domain, note) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        let changed = stmt.execute(params![src, src_lower, tgt, direction, domain, note])?;
        if changed > 0 {
            self.domain_terms_inserted += 1;
        }
        Ok(())
    }
}

fn join_unique(prefix: &str, items: &[String]) -> String {
    let mut seen = Vec::new();
    for item in items {
        let cleaned = normalize_nfc(item);
        if !cleaned.is_empty() && !seen.iter().any(|x: &String| x.eq_ignore_ascii_case(&cleaned)) {
            seen.push(cleaned);
        }
        if seen.len() >= 16 {
            break;
        }
    }
    if prefix.is_empty() {
        seen.join(", ")
    } else {
        format!("{prefix}{}", seen.join(", "))
    }
}
