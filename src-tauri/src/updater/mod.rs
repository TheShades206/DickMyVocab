use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use tauri::{AppHandle, Emitter};

use crate::models::{UpdateDownloadProgress, UpdateInfo};

pub const GITHUB_REPO: &str = "TheShades206/DickMyVocab";
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Deserialize)]
struct GithubReleaseResp {
    tag_name: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    published_at: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Deserialize)]
struct GithubAsset {
    name: String,
    size: u64,
    browser_download_url: String,
}

/// So sánh 2 chuỗi phiên bản SemVer (hỗ trợ tiền tố `v` hoặc hậu tố `-...`).
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    let parse = |s: &str| -> (u64, u64, u64) {
        let clean = s
            .trim()
            .trim_start_matches(['v', 'V'])
            .split(['-', '+'])
            .next()
            .unwrap_or("");
        let mut nums = clean.split('.').map(|p| p.parse::<u64>().unwrap_or(0));
        (
            nums.next().unwrap_or(0),
            nums.next().unwrap_or(0),
            nums.next().unwrap_or(0),
        )
    };
    parse(latest) > parse(current)
}

/// Kiểm tra phiên bản mới nhất trên GitHub Releases (không cần API key).
pub async fn check_for_updates(client: &reqwest::Client) -> Result<UpdateInfo> {
    let url = format!("https://api.github.com/repos/{GITHUB_REPO}/releases/latest");
    let resp = client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .timeout(std::time::Duration::from_secs(8))
        .send()
        .await
        .context("Không thể kết nối tới GitHub Releases")?;

    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        return Ok(UpdateInfo {
            current_version: CURRENT_VERSION.to_string(),
            latest_version: CURRENT_VERSION.to_string(),
            has_update: false,
            release_name: String::new(),
            release_notes: String::new(),
            published_at: String::new(),
            html_url: format!("https://github.com/{GITHUB_REPO}/releases"),
            download_url: None,
            asset_name: None,
            asset_size: 0,
        });
    }

    let resp = resp.error_for_status()?;
    let rel: GithubReleaseResp = resp.json().await?;
    let latest_clean = rel.tag_name.trim_start_matches(['v', 'V']).to_string();
    let has_update = is_newer_version(CURRENT_VERSION, &rel.tag_name);

    // Ưu tiên file cài đặt NSIS x64-setup.exe, fallback sang bất kỳ *-setup.exe nào
    let chosen_asset = rel
        .assets
        .iter()
        .find(|a| a.name.ends_with("x64-setup.exe"))
        .or_else(|| rel.assets.iter().find(|a| a.name.ends_with("-setup.exe")));

    Ok(UpdateInfo {
        current_version: CURRENT_VERSION.to_string(),
        latest_version: latest_clean,
        has_update,
        release_name: if rel.name.is_empty() {
            rel.tag_name.clone()
        } else {
            rel.name
        },
        release_notes: rel.body,
        published_at: rel.published_at,
        html_url: rel.html_url,
        download_url: chosen_asset.map(|a| a.browser_download_url.clone()),
        asset_name: chosen_asset.map(|a| a.name.clone()),
        asset_size: chosen_asset.map(|a| a.size).unwrap_or(0),
    })
}

/// Tải streaming file cài đặt `.exe` mới từ GitHub Releases, phát tiến trình và khởi chạy installer.
pub async fn download_and_install_update(
    app: AppHandle,
    client: reqwest::Client,
    download_url: String,
    asset_name: String,
) -> Result<()> {
    let safe_name = Path::new(&asset_name)
        .file_name()
        .and_then(|s| s.to_str())
        .filter(|s| s.ends_with(".exe"))
        .unwrap_or("DickMyVocab-update-setup.exe")
        .to_string();

    let update_dir = std::env::temp_dir().join("DickMyVocab-Update");
    std::fs::create_dir_all(&update_dir)?;
    let dest_path = update_dir.join(&safe_name);
    let tmp_path = update_dir.join(format!("{safe_name}.part"));
    if tmp_path.exists() {
        let _ = std::fs::remove_file(&tmp_path);
    }

    emit_progress(
        &app,
        0,
        0,
        0,
        "Đang kết nối máy chủ tải bản cập nhật...",
        false,
        None,
    );

    let mut resp = client
        .get(&download_url)
        .timeout(std::time::Duration::from_secs(300))
        .send()
        .await
        .context("Không tải được gói cập nhật")?
        .error_for_status()?;

    let total_bytes = resp.content_length().unwrap_or(0);
    let out_file = File::create(&tmp_path)?;
    let mut writer = BufWriter::with_capacity(256 * 1024, out_file);
    let mut downloaded_bytes: u64 = 0;
    let mut last_pct: u8 = 0;

    while let Some(chunk) = resp.chunk().await? {
        writer.write_all(&chunk)?;
        downloaded_bytes += chunk.len() as u64;
        if total_bytes > 0 {
            let pct = ((downloaded_bytes.saturating_mul(100)) / total_bytes).min(99) as u8;
            if pct >= last_pct + 2 || pct == 99 {
                last_pct = pct;
                emit_progress(
                    &app,
                    pct,
                    downloaded_bytes,
                    total_bytes,
                    "Đang tải bản cập nhật...",
                    false,
                    None,
                );
            }
        }
    }
    writer.flush()?;
    drop(writer);

    if downloaded_bytes < 1_000_000 {
        let _ = std::fs::remove_file(&tmp_path);
        let msg = "Tệp cập nhật tải về không hợp lệ (kích thước quá nhỏ)";
        emit_progress(&app, 0, downloaded_bytes, total_bytes, msg, false, Some(msg));
        return Err(anyhow!(msg));
    }

    if dest_path.exists() {
        let _ = std::fs::remove_file(&dest_path);
    }
    std::fs::rename(&tmp_path, &dest_path)?;

    emit_progress(
        &app,
        100,
        downloaded_bytes,
        total_bytes.max(downloaded_bytes),
        "Đã tải xong. Đang mở trình cài đặt...",
        true,
        None,
    );

    std::process::Command::new(&dest_path)
        .spawn()
        .with_context(|| format!("Không thể mở trình cài đặt: {}", dest_path.display()))?;

    tokio::time::sleep(std::time::Duration::from_millis(600)).await;
    app.exit(0);
    Ok(())
}

fn emit_progress(
    app: &AppHandle,
    percent: u8,
    downloaded_bytes: u64,
    total_bytes: u64,
    status: &str,
    finished: bool,
    error: Option<&str>,
) {
    let payload = UpdateDownloadProgress {
        percent,
        downloaded_bytes,
        total_bytes,
        status: status.to_string(),
        finished,
        error: error.map(|s| s.to_string()),
    };
    let _ = app.emit("update-download-progress", &payload);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_version_comparison() {
        assert!(is_newer_version("0.1.0", "0.1.1"));
        assert!(is_newer_version("0.1.0", "v0.2.0"));
        assert!(is_newer_version("0.1.9", "1.0.0"));
        assert!(!is_newer_version("0.1.0", "v0.1.0"));
        assert!(!is_newer_version("0.2.0", "0.1.9"));
        assert!(!is_newer_version("1.0.0", "v0.9.9"));
    }
}
