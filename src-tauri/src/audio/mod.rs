use anyhow::Result;
use sha2::{Digest, Sha256};
use std::path::Path;

/// Tải và lưu cache file phát âm MP3 vào `%LOCALAPPDATA%\DickMyVocab\audio\` để dùng lại offline.
/// Trả về dữ liệu audio dạng base64 data URL (`data:audio/mpeg;base64,...`) hoặc đọc từ cache.
pub async fn get_or_fetch_audio_base64(
    client: &reqwest::Client,
    audio_dir: &Path,
    audio_url: &str,
    offline_only: bool,
) -> Result<String> {
    let mut hasher = Sha256::new();
    hasher.update(audio_url.as_bytes());
    let hash_hex = format!("{:x}", hasher.finalize());
    let cache_path = audio_dir.join(format!("{}.mp3", &hash_hex[..24]));

    let bytes = if cache_path.exists() {
        std::fs::read(&cache_path)?
    } else {
        if offline_only {
            anyhow::bail!("offline_no_cache");
        }
        let resp = client
            .get(audio_url)
            .timeout(std::time::Duration::from_secs(6))
            .send()
            .await?
            .error_for_status()?;
        let data = resp.bytes().await?.to_vec();
        if !data.is_empty() {
            let _ = std::fs::write(&cache_path, &data);
        }
        data
    };

    Ok(format!("data:audio/mpeg;base64,{}", encode_base64(&bytes)))
}

fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((triple >> 18) & 0x3F) as usize] as char);
        out.push(TABLE[((triple >> 12) & 0x3F) as usize] as char);
        out.push(if chunk.len() > 1 {
            TABLE[((triple >> 6) & 0x3F) as usize] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[(triple & 0x3F) as usize] as char
        } else {
            '='
        });
    }
    out
}
