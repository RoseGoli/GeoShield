use crate::models::{ActionResult, UpdateState, APP_VERSION};
use futures_util::StreamExt;
use serde::Deserialize;
use std::path::PathBuf;
use std::time::Duration;
use tokio::io::AsyncWriteExt;

const GITHUB_OWNER: &str = "RoseGoli";
const GITHUB_REPO: &str = "GeoShield";

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    html_url: String,
    body: Option<String>,
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Clone)]
pub struct PendingRelease {
    pub version: String,
    pub download_url: String,
    pub asset_name: String,
}

fn normalize_version(raw: &str) -> String {
    raw.trim().trim_start_matches(['v', 'V']).to_string()
}

fn is_newer_version(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> (u32, u32, u32) {
        let mut parts = s.split('.');
        let a = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let b = parts.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let c = parts
            .next()
            .and_then(|x| x.split('-').next())
            .and_then(|x| x.parse().ok())
            .unwrap_or(0);
        (a, b, c)
    };
    parse(latest) > parse(current)
}

fn make_client(timeout_secs: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(timeout_secs))
        .user_agent(format!("GeoShield/{}", APP_VERSION))
        .build()
        .map_err(|e| e.to_string())
}

pub async fn check_for_updates() -> (UpdateState, Option<PendingRelease>, ActionResult) {
    let now = chrono::Utc::now().to_rfc3339();
    let client = match make_client(12) {
        Ok(c) => c,
        Err(e) => {
            let state = UpdateState {
                status: "error".into(),
                current_version: APP_VERSION.into(),
                message: e.clone(),
                checked_at: Some(now),
                ..Default::default()
            };
            return (state, None, ActionResult::err(e));
        }
    };

    let url = format!(
        "https://api.github.com/repos/{}/{}/releases/latest",
        GITHUB_OWNER, GITHUB_REPO
    );
    let resp = match client
        .get(&url)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            let msg = format!("Update check failed: {}", e);
            let state = UpdateState {
                status: "error".into(),
                current_version: APP_VERSION.into(),
                message: msg.clone(),
                checked_at: Some(now),
                ..Default::default()
            };
            return (state, None, ActionResult::err(msg));
        }
    };

    if !resp.status().is_success() {
        let msg = format!("GitHub API returned HTTP {}", resp.status().as_u16());
        let state = UpdateState {
            status: "error".into(),
            current_version: APP_VERSION.into(),
            message: msg.clone(),
            checked_at: Some(now),
            ..Default::default()
        };
        return (state, None, ActionResult::err(msg));
    }

    let release: GithubRelease = match resp.json().await {
        Ok(r) => r,
        Err(e) => {
            let msg = format!("Failed to parse GitHub release: {}", e);
            let state = UpdateState {
                status: "error".into(),
                current_version: APP_VERSION.into(),
                message: msg.clone(),
                checked_at: Some(now),
                ..Default::default()
            };
            return (state, None, ActionResult::err(msg));
        }
    };

    let latest = normalize_version(&release.tag_name);
    let current = normalize_version(APP_VERSION);

    if !is_newer_version(&latest, &current) {
        let state = UpdateState {
            status: "up-to-date".into(),
            current_version: current.clone(),
            latest_version: Some(latest),
            release_notes: release.body,
            release_url: Some(release.html_url),
            download_progress: 0,
            message: format!("GeoShield v{} is up to date.", current),
            checked_at: Some(now),
        };
        return (state, None, ActionResult::ok("GeoShield is up to date."));
    }

    // Prefer single standalone GeoShield-Portable.exe (~6 MB) for instant in-place swap!
    // Never uninstalls/reinstalls the app.
    let preferred_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("GeoShield-Portable.exe"))
        .or_else(|| {
            release
                .assets
                .iter()
                .find(|a| a.name.eq_ignore_ascii_case("GeoShield.exe"))
        })
        .or_else(|| {
            release.assets.iter().find(|a| {
                a.name.to_lowercase().ends_with(".exe")
                    && !a.name.to_lowercase().contains("setup")
            })
        });

    let Some(asset) = preferred_asset else {
        let msg = format!("v{} found, but no standalone .exe asset available.", latest);
        let state = UpdateState {
            status: "error".into(),
            current_version: current,
            latest_version: Some(latest),
            release_url: Some(release.html_url),
            message: msg.clone(),
            checked_at: Some(now),
            ..Default::default()
        };
        return (state, None, ActionResult::err(msg));
    };

    let mb = (asset.size as f64) / (1024.0 * 1024.0);
    let pending = PendingRelease {
        version: latest.clone(),
        download_url: asset.browser_download_url.clone(),
        asset_name: asset.name.clone(),
    };
    let state = UpdateState {
        status: "available".into(),
        current_version: current,
        latest_version: Some(latest.clone()),
        release_notes: release.body,
        release_url: Some(release.html_url),
        download_progress: 0,
        message: format!("Update v{} available ({:.1} MB instant swap).", latest, mb),
        checked_at: Some(now),
    };

    (
        state,
        Some(pending),
        ActionResult::ok(format!("Update v{} available.", latest)),
    )
}

/// Downloads the standalone Tauri `.exe` (~5-8 MB) with progress callback, validates the PE `'MZ'`
/// header, and spawns a tiny detached PowerShell/cmd swapper to replace the running `.exe` in-place
/// (zero uninstall/reinstall) and relaunch cleanly.
pub async fn download_and_stage_update<F>(
    pending: &PendingRelease,
    on_progress: F,
) -> Result<PathBuf, String>
where
    F: Fn(u8) + Send + Sync,
{
    let client = make_client(180)?;
    let resp = client
        .get(&pending.download_url)
        .send()
        .await
        .map_err(|e| format!("Download failed: {}", e))?;

    if !resp.status().is_success() {
        return Err(format!("Download returned HTTP {}", resp.status().as_u16()));
    }

    let total = resp.content_length().unwrap_or(0);
    let tmp_dir = std::env::temp_dir().join("GeoShield-Updates");
    tokio::fs::create_dir_all(&tmp_dir)
        .await
        .map_err(|e| e.to_string())?;
    let dest_path = tmp_dir.join(format!("GeoShield-{}.exe", pending.version));

    let mut file = tokio::fs::File::create(&dest_path)
        .await
        .map_err(|e| e.to_string())?;
    let mut stream = resp.bytes_stream();
    let mut downloaded: u64 = 0;
    let mut last_pct: u8 = 0;

    while let Some(chunk_res) = stream.next().await {
        let chunk = chunk_res.map_err(|e| format!("Stream error: {}", e))?;
        file.write_all(&chunk).await.map_err(|e| e.to_string())?;
        downloaded += chunk.len() as u64;
        if total > 0 {
            let pct = ((downloaded * 100) / total).min(100) as u8;
            if pct >= last_pct.saturating_add(3) || pct == 100 {
                last_pct = pct;
                on_progress(pct);
            }
        }
    }
    file.flush().await.map_err(|e| e.to_string())?;
    drop(file);

    // Validate Windows PE executable header ('MZ') & sanity size (> 500 KB)
    let bytes = tokio::fs::read(&dest_path)
        .await
        .map_err(|e| e.to_string())?;
    if bytes.len() < 500_000 || bytes.get(0..2) != Some(b"MZ") {
        let _ = tokio::fs::remove_file(&dest_path).await;
        return Err("Downloaded file is not a valid Windows executable.".to_string());
    }

    Ok(dest_path)
}

#[cfg(windows)]
pub fn launch_inplace_swap_and_relaunch(staged_exe: &PathBuf) -> Result<(), String> {
    use std::os::windows::process::CommandExt;

    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let current_pid = std::process::id();
    let tmp_dir = std::env::temp_dir().join("GeoShield-Updates");
    let script_path = tmp_dir.join("apply-inplace-update.ps1");

    let cur_str = current_exe.to_string_lossy().replace('\'', "''");
    let new_str = staged_exe.to_string_lossy().replace('\'', "''");
    let work_dir = current_exe
        .parent()
        .map(|p| p.to_string_lossy().replace('\'', "''"))
        .unwrap_or_default();

    let script = format!(
        r#"$ErrorActionPreference = 'SilentlyContinue'
$pidToWait = {pid}
for ($i = 0; $i -lt 60; $i++) {{
  if (-not (Get-Process -Id $pidToWait -ErrorAction SilentlyContinue)) {{ break }}
  Start-Sleep -Milliseconds 150
}}
Start-Sleep -Milliseconds 250
$replaced = $false
for ($j = 0; $j -lt 15; $j++) {{
  try {{
    Copy-Item -LiteralPath '{new_exe}' -Destination '{cur_exe}' -Force -ErrorAction Stop
    $replaced = $true
    break
  }} catch {{
    Start-Sleep -Milliseconds 300
  }}
}}
if ($replaced) {{
  Remove-Item -LiteralPath '{new_exe}' -Force -ErrorAction SilentlyContinue
}}
Start-Process -FilePath '{cur_exe}' -WorkingDirectory '{work_dir}'
Remove-Item -LiteralPath $MyInvocation.MyCommand.Path -Force -ErrorAction SilentlyContinue
"#,
        pid = current_pid,
        new_exe = new_str,
        cur_exe = cur_str,
        work_dir = work_dir
    );

    std::fs::write(&script_path, script).map_err(|e| e.to_string())?;

    const DETACHED_PROCESS: u32 = 0x0000_0008;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    std::process::Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-WindowStyle",
            "Hidden",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
            &script_path.to_string_lossy(),
        ])
        .creation_flags(DETACHED_PROCESS | CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Failed to spawn updater script: {}", e))?;

    Ok(())
}

#[cfg(not(windows))]
pub fn launch_inplace_swap_and_relaunch(_staged_exe: &PathBuf) -> Result<(), String> {
    Err("In-place updates are only supported on Windows.".to_string())
}
