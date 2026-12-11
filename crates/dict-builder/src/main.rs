use anyhow::{Context, Result};
use chrono::Utc;
use clap::{Parser, ValueEnum};
use rusqlite::{params, Connection};
use std::fs::File;
use std::io::{BufWriter, Read};
use std::path::{Path, PathBuf};
use std::time::Instant;

mod compress;
mod normalize;
mod parsers;
mod schema;
mod storage;

use parsers::kaikki::KaikkiMode;
use storage::DictWriter;

#[derive(Clone, Copy, Debug, ValueEnum, PartialEq, Eq)]
enum BuildProfile {
    /// Nhanh (~vài giây): mẫu FVDP + ContextLexicon để test nhanh
    Dev,
    /// Đầy đủ (~250k–400k+ mục từ): FVDP Anh-Việt + Việt-Anh + Wiktionary VI-EN + ScienceGlossary + Wikipedia Bilingual + ContextLexicon
    Full,
    /// Siêu lớn: toàn bộ Full + tải thêm dump JSONL trực tiếp từ kaikki.org
    Ultra,
}

impl BuildProfile {
    fn as_str(&self) -> &'static str {
        match self {
            BuildProfile::Dev => "dev",
            BuildProfile::Full => "full",
            BuildProfile::Ultra => "ultra",
        }
    }
}

#[derive(Parser, Debug)]
#[command(name = "dict-builder", about = "Biên dịch kho từ điển đa nguồn Anh-Việt cho DickMyVocab")]
struct Cli {
    /// Hồ sơ dữ liệu: dev | full | ultra
    #[arg(long, value_enum, default_value_t = BuildProfile::Full)]
    profile: BuildProfile,

    /// Thư mục cache các file nguồn tải về
    #[arg(long, default_value = "data-cache")]
    cache_dir: PathBuf,

    /// Đường dẫn file đầu ra nén .db.zst
    #[arg(long, default_value = "src-tauri/resources/dictionary.db.zst")]
    output: PathBuf,

    /// Giữ lại bản SQLite chưa nén tại đường dẫn này (tuỳ chọn)
    #[arg(long)]
    keep_uncompressed: Option<PathBuf>,
}

const URL_ANHVET_FVDP: &str =
    "https://raw.githubusercontent.com/yenthanh132/avdict-database-sqlite-converter/master/anhviet109K.txt";
const URL_VIETANH_FVDP: &str =
    "https://raw.githubusercontent.com/yenthanh132/avdict-database-sqlite-converter/master/vietanh.txt";
const URL_WIKT_VI_EN_TSV: &str =
    "https://raw.githubusercontent.com/Trannosaur/published_dicts/master/vi2enwikitxt.txt";
const URL_WIKI_BILINGUAL_TSV: &str =
    "https://raw.githubusercontent.com/Trannosaur/published_dicts/master/parallelcorpus-article-names-2020-vi-en_wiki.txt";
const URL_SCIENCE_PHYSICS_JSONL: &str =
    "https://raw.githubusercontent.com/skypediacode/english-vietnamese-dictionary/main/data/physics/physics_en_vi.jsonl";

const URL_KAIKKI_VI_EN: &str =
    "https://kaikki.org/dictionary/Vietnamese/kaikki.org-dictionary-Vietnamese.jsonl.gz";
const URL_VIWIKTIONARY: &str =
    "https://kaikki.org/viwiktionary/raw-wiktextract-data.jsonl.gz";
const URL_KAIKKI_EN_FULL: &str =
    "https://kaikki.org/dictionary/English/kaikki.org-dictionary-English.jsonl.gz";

fn main() -> Result<()> {
    let cli = Cli::parse();
    let started = Instant::now();

    std::fs::create_dir_all(&cli.cache_dir)?;
    let raw_db_path = cli
        .keep_uncompressed
        .clone()
        .unwrap_or_else(|| cli.cache_dir.join("dictionary_build_tmp.db"));
    if raw_db_path.exists() {
        std::fs::remove_file(&raw_db_path)?;
    }

    println!(
        "[dict-builder] Bắt đầu biên dịch kho từ điển (profile={})...",
        cli.profile.as_str()
    );

    let anhviet_path = ensure_cached(&cli.cache_dir.join("anhviet109K.txt"), URL_ANHVET_FVDP)?;
    let vietanh_path = ensure_cached(&cli.cache_dir.join("vietanh.txt"), URL_VIETANH_FVDP)?;

    let mut conn = Connection::open(&raw_db_path)?;
    schema::init_schema(&conn)?;

    let mut active_sources: Vec<&'static str> = vec!["FVDP-HoNgocDuc", "ContextLexicon"];

    let dev_limit = if cli.profile == BuildProfile::Dev {
        Some(4_000usize)
    } else {
        None
    };

    // 1. Nạp Context Lexicon
    {
        let tx = conn.transaction()?;
        let mut writer = DictWriter::new(&tx);
        let n = parsers::curated_context::import_curated_context(&mut writer)?;
        tx.commit()?;
        println!("[dict-builder] + ContextLexicon: {n} cặp thuật ngữ đa nghĩa");
    }

    // 2. Nạp FVDP Anh-Việt 109k
    {
        let tx = conn.transaction()?;
        let mut writer = DictWriter::new(&tx);
        let n = parsers::fvdp::import_fvdp_file(
            &anhviet_path,
            "en_vi",
            "FVDP-AnhViet",
            dev_limit,
            &mut writer,
        )?;
        let ex = writer.examples_inserted;
        tx.commit()?;
        println!("[dict-builder] + FVDP Anh-Việt: {n} mục từ, {ex} ví dụ");
    }

    // 3. Nạp FVDP Việt-Anh
    {
        let tx = conn.transaction()?;
        let mut writer = DictWriter::new(&tx);
        let n = parsers::fvdp::import_fvdp_file(
            &vietanh_path,
            "vi_en",
            "FVDP-VietAnh",
            dev_limit,
            &mut writer,
        )?;
        tx.commit()?;
        println!("[dict-builder] + FVDP Việt-Anh: {n} mục từ");
    }

    // 4. Với profile Full / Ultra: nạp các kho Wiktionary & Từ điển song ngữ tốc độ cao trên GitHub CDN
    if cli.profile != BuildProfile::Dev {
        let wikt_vi_path = ensure_cached(
            &cli.cache_dir.join("vi2enwikitxt.txt"),
            URL_WIKT_VI_EN_TSV,
        )?;
        {
            let tx = conn.transaction()?;
            let mut writer = DictWriter::new(&tx);
            let n = parsers::github_sources::import_wiktionary_vi_en_tsv(
                &wikt_vi_path,
                &mut writer,
            )?;
            let ex = writer.examples_inserted;
            tx.commit()?;
            println!("[dict-builder] + Wiktionary Việt-Anh: {n} mục từ, {ex} ví dụ song ngữ");
            active_sources.push("Wiktionary-EN");
        }

        let sci_path = ensure_cached(
            &cli.cache_dir.join("physics_en_vi.jsonl"),
            URL_SCIENCE_PHYSICS_JSONL,
        )?;
        {
            let tx = conn.transaction()?;
            let mut writer = DictWriter::new(&tx);
            let n = parsers::github_sources::import_science_jsonl(&sci_path, &mut writer)?;
            tx.commit()?;
            println!("[dict-builder] + ScienceGlossary (Anh-Việt chuyên ngành): {n} thuật ngữ");
            active_sources.push("ScienceGlossary");
        }

        let wiki_bi_path = ensure_cached(
            &cli.cache_dir.join("wiki_vi_en_bilingual.txt"),
            URL_WIKI_BILINGUAL_TSV,
        )?;
        {
            let tx = conn.transaction()?;
            let mut writer = DictWriter::new(&tx);
            let n = parsers::github_sources::import_wikipedia_bilingual_tsv(
                &wiki_bi_path,
                140_000,
                &mut writer,
            )?;
            tx.commit()?;
            println!("[dict-builder] + Wikipedia Bilingual Lexicon: {n} cặp thuật ngữ Anh <-> Việt");
            active_sources.push("Wikipedia-Lexicon");
        }
    }

    // 5. Với profile Ultra: tải thêm dump trực tiếp từ kaikki.org
    if cli.profile == BuildProfile::Ultra {
        let kaikki_vi_path = ensure_cached(
            &cli.cache_dir.join("kaikki-vietnamese.jsonl.gz"),
            URL_KAIKKI_VI_EN,
        )?;
        {
            let tx = conn.transaction()?;
            let mut writer = DictWriter::new(&tx);
            let n = parsers::kaikki::import_kaikki_gz(
                &kaikki_vi_path,
                KaikkiMode::EnWiktionaryVietnamese,
                None,
                &mut writer,
            )?;
            tx.commit()?;
            println!("[dict-builder] + Kaikki Vietnamese: {n} bản ghi");
        }

        let viwik_path = ensure_cached(
            &cli.cache_dir.join("viwiktionary-raw.jsonl.gz"),
            URL_VIWIKTIONARY,
        )?;
        {
            let tx = conn.transaction()?;
            let mut writer = DictWriter::new(&tx);
            let n = parsers::kaikki::import_kaikki_gz(
                &viwik_path,
                KaikkiMode::ViWiktionary,
                None,
                &mut writer,
            )?;
            tx.commit()?;
            println!("[dict-builder] + ViWiktionary: {n} bản ghi");
            active_sources.push("Wiktionary-VI");
        }

        let kaikki_en_path = ensure_cached(
            &cli.cache_dir.join("kaikki-english.jsonl.gz"),
            URL_KAIKKI_EN_FULL,
        )?;
        let tx = conn.transaction()?;
        let mut writer = DictWriter::new(&tx);
        let n = parsers::kaikki::import_kaikki_gz(
            &kaikki_en_path,
            KaikkiMode::EnWiktionaryEnglish,
            None,
            &mut writer,
        )?;
        tx.commit()?;
        println!("[dict-builder] + English Wiktionary Full: {n} bản ghi");
    }

    // 6. Tạo index & FTS5
    schema::finalize_indexes(&conn)?;

    // 7. Ghi thống kê vào bảng meta
    let entry_count: i64 = conn.query_row("SELECT COUNT(*) FROM entries", [], |r| r.get(0))?;
    let en_vi_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM entries WHERE direction = 'en_vi'",
        [],
        |r| r.get(0),
    )?;
    let vi_en_count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM entries WHERE direction = 'vi_en'",
        [],
        |r| r.get(0),
    )?;
    let sense_count: i64 = conn.query_row("SELECT COUNT(*) FROM senses", [], |r| r.get(0))?;
    let example_count: i64 = conn.query_row("SELECT COUNT(*) FROM examples", [], |r| r.get(0))?;
    let domain_term_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM domain_terms", [], |r| r.get(0))?;

    let built_at = Utc::now().to_rfc3339();
    let sources_json = serde_json::to_string(&active_sources)?;
    let meta_rows = [
        ("entry_count", entry_count.to_string()),
        ("en_vi_count", en_vi_count.to_string()),
        ("vi_en_count", vi_en_count.to_string()),
        ("sense_count", sense_count.to_string()),
        ("example_count", example_count.to_string()),
        ("domain_term_count", domain_term_count.to_string()),
        ("sources_json", sources_json),
        ("built_at", built_at),
        ("profile", cli.profile.as_str().to_string()),
        ("version", "2026.12.1".to_string()),
    ];
    for (k, v) in meta_rows {
        conn.execute(
            "INSERT OR REPLACE INTO meta (key, value) VALUES (?1, ?2)",
            params![k, v],
        )?;
    }

    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE); PRAGMA journal_mode = DELETE; ANALYZE;")?;
    drop(conn);

    let raw_size = std::fs::metadata(&raw_db_path)?.len();
    println!(
        "[dict-builder] Tổng hợp xong: {entry_count} mục từ ({en_vi_count} Anh-Việt, {vi_en_count} Việt-Anh), {sense_count} nghĩa, {example_count} ví dụ, {domain_term_count} thuật ngữ ngữ cảnh."
    );
    println!(
        "[dict-builder] Đang nén ({:.1} MB thô) -> {}...",
        raw_size as f64 / (1024.0 * 1024.0),
        cli.output.display()
    );

    let compressed_size = compress::compress_zstd(&raw_db_path, &cli.output, 9)?;

    if cli.keep_uncompressed.is_none() && raw_db_path.exists() {
        let _ = std::fs::remove_file(&raw_db_path);
    }

    println!(
        "[dict-builder] Hoàn tất sau {:.1}s! Kích thước nén: {:.1} MB -> {}",
        started.elapsed().as_secs_f64(),
        compressed_size as f64 / (1024.0 * 1024.0),
        cli.output.display()
    );

    Ok(())
}

fn ensure_cached(dest: &Path, url: &str) -> Result<PathBuf> {
    if dest.exists() {
        let len = std::fs::metadata(dest)?.len();
        if len > 1024 {
            println!(
                "[dict-builder] Dùng cache sẵn có: {} ({:.1} MB)",
                dest.display(),
                len as f64 / (1024.0 * 1024.0)
            );
            return Ok(dest.to_path_buf());
        }
    }

    println!("[dict-builder] Đang tải từ nguồn uy tín: {url}");
    let client = reqwest::blocking::Client::builder()
        .user_agent("DickMyVocab-DictBuilder/1.0")
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(300))
        .build()?;

    let mut resp = client
        .get(url)
        .send()
        .with_context(|| format!("Không thể kết nối tới {url}"))?
        .error_for_status()
        .with_context(|| format!("Server trả lỗi khi tải {url}"))?;

    let tmp_path = dest.with_extension("part");
    let out_file = File::create(&tmp_path)?;
    let mut writer = BufWriter::with_capacity(256 * 1024, out_file);
    let mut buf = [0u8; 64 * 1024];
    let mut total: u64 = 0;

    loop {
        let n = resp.read(&mut buf)?;
        if n == 0 {
            break;
        }
        std::io::Write::write_all(&mut writer, &buf[..n])?;
        total += n as u64;
    }
    std::io::Write::flush(&mut writer)?;
    drop(writer);

    std::fs::rename(&tmp_path, dest)?;
    println!(
        "[dict-builder] Đã tải xong {} ({:.1} MB)",
        dest.display(),
        total as f64 / (1024.0 * 1024.0)
    );
    Ok(dest.to_path_buf())
}
