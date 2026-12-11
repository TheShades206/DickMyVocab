use anyhow::Result;
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

/// Nén database SQLite thành `.db.zst` bằng zstd streaming để không tốn nhiều RAM.
pub fn compress_zstd(input_db: &Path, output_zst: &Path, level: i32) -> Result<u64> {
    if let Some(parent) = output_zst.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let in_file = File::open(input_db)?;
    let mut reader = BufReader::with_capacity(256 * 1024, in_file);

    let out_file = File::create(output_zst)?;
    let writer = BufWriter::with_capacity(256 * 1024, out_file);
    let mut encoder = zstd::stream::Encoder::new(writer, level)?;
    std::io::copy(&mut reader, &mut encoder)?;
    encoder.finish()?;

    let size = std::fs::metadata(output_zst)?.len();
    Ok(size)
}
