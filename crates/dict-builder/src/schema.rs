use anyhow::Result;
use rusqlite::Connection;

/// Khởi tạo toàn bộ bảng và chỉ mục SQLite cho kho từ điển DickMyVocab.
pub fn init_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        r#"
        PRAGMA journal_mode = WAL;
        PRAGMA synchronous = NORMAL;
        PRAGMA temp_store = FILE;
        PRAGMA cache_size = -16000;
        PRAGMA foreign_keys = OFF;

        CREATE TABLE IF NOT EXISTS entries (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            word TEXT NOT NULL,
            word_lower TEXT NOT NULL,
            word_ascii TEXT NOT NULL,
            direction TEXT NOT NULL CHECK(direction IN ('en_vi', 'vi_en')),
            ipa_uk TEXT NOT NULL DEFAULT '',
            ipa_us TEXT NOT NULL DEFAULT '',
            ipa_vi TEXT NOT NULL DEFAULT '',
            sources TEXT NOT NULL DEFAULT '',
            domains TEXT NOT NULL DEFAULT '',
            synonyms TEXT NOT NULL DEFAULT '',
            antonyms TEXT NOT NULL DEFAULT '',
            frequency_rank INTEGER NOT NULL DEFAULT 999999,
            UNIQUE(word_lower, direction)
        );

        CREATE TABLE IF NOT EXISTS senses (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            entry_id INTEGER NOT NULL,
            pos TEXT NOT NULL DEFAULT '',
            domain TEXT NOT NULL DEFAULT 'general',
            definition TEXT NOT NULL,
            source TEXT NOT NULL,
            sort_order INTEGER NOT NULL DEFAULT 0
        );

        CREATE TABLE IF NOT EXISTS examples (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            entry_id INTEGER NOT NULL,
            sense_id INTEGER,
            source_text TEXT NOT NULL,
            target_text TEXT NOT NULL,
            direction TEXT NOT NULL CHECK(direction IN ('en_vi', 'vi_en')),
            domain TEXT NOT NULL DEFAULT 'general',
            source TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS domain_terms (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            source_term TEXT NOT NULL,
            source_lower TEXT NOT NULL,
            target_term TEXT NOT NULL,
            direction TEXT NOT NULL CHECK(direction IN ('en_vi', 'vi_en')),
            domain TEXT NOT NULL,
            note TEXT NOT NULL DEFAULT '',
            UNIQUE(source_lower, target_term, direction, domain)
        );

        CREATE TABLE IF NOT EXISTS meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        "#,
    )?;
    Ok(())
}

/// Tạo toàn bộ chỉ mục B-tree và bảng FTS5 sau khi nạp xong dữ liệu để tăng tốc độ build.
pub fn finalize_indexes(conn: &Connection) -> Result<()> {
    println!("[dict-builder] Đang tạo chỉ mục B-tree và bảng tìm kiếm FTS5...");
    conn.execute_batch(
        r#"
        CREATE INDEX IF NOT EXISTS idx_entries_dir_lower ON entries(direction, word_lower);
        CREATE INDEX IF NOT EXISTS idx_entries_dir_ascii ON entries(direction, word_ascii);
        CREATE INDEX IF NOT EXISTS idx_entries_lower ON entries(word_lower);
        CREATE INDEX IF NOT EXISTS idx_entries_ascii ON entries(word_ascii);
        CREATE INDEX IF NOT EXISTS idx_senses_entry_id ON senses(entry_id);
        CREATE INDEX IF NOT EXISTS idx_examples_entry_id ON examples(entry_id);
        CREATE INDEX IF NOT EXISTS idx_domain_terms_lookup ON domain_terms(direction, source_lower);
        CREATE INDEX IF NOT EXISTS idx_domain_terms_domain ON domain_terms(direction, domain, source_lower);

        DROP TABLE IF EXISTS entries_fts;
        CREATE VIRTUAL TABLE entries_fts USING fts5(
            word,
            word_ascii,
            preview,
            content='',
            tokenize='unicode61 remove_diacritics 2'
        );

        INSERT INTO entries_fts(rowid, word, word_ascii, preview)
        SELECT
            e.id,
            e.word,
            e.word_ascii,
            COALESCE(
                (SELECT s.definition FROM senses s WHERE s.entry_id = e.id ORDER BY s.sort_order ASC, s.id ASC LIMIT 1),
                ''
            )
        FROM entries e;

        DROP TABLE IF EXISTS examples_fts;
        CREATE VIRTUAL TABLE examples_fts USING fts5(
            source_text,
            target_text,
            content='',
            tokenize='unicode61 remove_diacritics 2'
        );

        INSERT INTO examples_fts(rowid, source_text, target_text)
        SELECT id, source_text, target_text FROM examples;
        "#,
    )?;
    Ok(())
}
