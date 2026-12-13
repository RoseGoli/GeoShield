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

    // Select platform-appropriate standalone binary for instant atomic in-place swap:
    // - Windows: GeoShield-Portable.exe (identical binary to NSIS Setup, zero uninstall/reinstall)
    // - Linux:   GeoShield-Linux-x86_64.AppImage
    #[cfg(windows)]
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

    #[cfg(not(windows))]
    let preferred_asset = release
        .assets
        .iter()
        .find(|a| a.name.eq_ignore_ascii_case("GeoShield-Linux-x86_64.AppImage"))
        .or_else(|| {
            release
                .assets
                .iter()
                .find(|a| a.name.to_lowercase().ends_with(".appimage"))
        });

    let Some(asset) = preferred_asset else {
        #[cfg(windows)]
        let msg = format!("v{} found, but no standalone .exe asset available.", latest);
        #[cfg(not(windows))]
        let msg = format!("v{} found, but no Linux .AppImage asset available.", latest);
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
    #[cfg(windows)]
    let dest_path = tmp_dir.join(format!("GeoShield-{}.exe", pending.version));
    #[cfg(not(windows))]
    let dest_path = tmp_dir.join(format!("GeoShield-{}.AppImage", pending.version));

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
        if let Some(raw_pct) = (downloaded * 100).checked_div(total) {
            let pct = raw_pct.min(100) as u8;
            if pct >= last_pct.saturating_add(3) || pct == 100 {
                last_pct = pct;
                on_progress(pct);
            }
        }
    }
    file.flush().await.map_err(|e| e.to_string())?;
    drop(file);

    // Validate downloaded executable header & sanity size (> 500 KB)
    let bytes = tokio::fs::read(&dest_path)
        .await
        .map_err(|e| e.to_string())?;
    #[cfg(windows)]
    if bytes.len() < 500_000 || bytes.get(0..2) != Some(b"MZ") {
        let _ = tokio::fs::remove_file(&dest_path).await;
        return Err("Downloaded file is not a valid Windows executable.".to_string());
    }
    #[cfg(not(windows))]
    if bytes.len() < 500_000 || bytes.get(0..4) != Some(b"\x7fELF") {
        let _ = tokio::fs::remove_file(&dest_path).await;
        return Err("Downloaded file is not a valid Linux AppImage binary.".to_string());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dest_path, std::fs::Permissions::from_mode(0o755));
    }

    Ok(dest_path)
}

#[cfg(windows)]
fn sync_installed_display_version(new_version: &str) {
    for key in [
        "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\GeoShield",
        "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\GeoShield",
    ] {
        let existing = crate::win_utils::query_registry_value(key, "DisplayVersion");
        if existing.existed {
            crate::win_utils::set_registry_sz(key, "DisplayVersion", new_version);
        }
    }
}

/// Atomically swaps the running Windows executable IN-PLACE with ZERO PowerShell/batch scripts!
/// Also updates Windows Uninstall `DisplayVersion` when GeoShield was installed via Setup.
#[cfg(windows)]
pub fn apply_inplace_swap_and_relaunch(
    staged_exe: &PathBuf,
    new_version: &str,
) -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let current_exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let old_exe = current_exe.with_extension("exe.old");
    let work_dir = current_exe
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));

    // 1. Clean up any leftover `.exe.old` from a prior update
    let _ = std::fs::remove_file(&old_exe);

    // 2. Rename currently running executable out of the way (allowed on Windows!)
    std::fs::rename(&current_exe, &old_exe)
        .map_err(|e| format!("Could not move current executable for update: {}", e))?;

    // 3. Copy the newly downloaded & validated executable into place
    if let Err(copy_err) = std::fs::copy(staged_exe, &current_exe) {
        // Roll back immediately so the app is never broken
        let _ = std::fs::rename(&old_exe, &current_exe);
        return Err(format!("Could not install updated executable: {}", copy_err));
    }

    // Keep Windows "Installed Apps" version in sync if installed via NSIS Setup
    sync_installed_display_version(new_version);

    // Remove temporary downloaded file
    let _ = std::fs::remove_file(staged_exe);

    // 4. Release single-instance mutex BEFORE spawning the updated binary
    crate::win_utils::release_single_instance_mutex();

    // 5. Launch updated binary via ShellExecuteW ("open" respects embedded requireAdministrator UAC!)
    let verb: Vec<u16> = OsStr::new("open").encode_wide().chain(Some(0)).collect();
    let file: Vec<u16> = current_exe
        .as_os_str()
        .encode_wide()
        .chain(Some(0))
        .collect();
    let dir: Vec<u16> = work_dir.as_os_str().encode_wide().chain(Some(0)).collect();

    let res = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            dir.as_ptr(),
            SW_SHOWNORMAL,
        )
    };

    if (res as isize) <= 32 {
        return Err(format!(
            "Update installed to {}, please relaunch GeoShield manually (ShellExecute code {}).",
            current_exe.to_string_lossy(),
            res as isize
        ));
    }

    Ok(())
}

/// Atomically swaps the running Linux AppImage in-place and relaunches it.
#[cfg(not(windows))]
pub fn apply_inplace_swap_and_relaunch(
    staged_exe: &PathBuf,
    new_version: &str,
) -> Result<(), String> {
    let appimage_env = std::env::var("APPIMAGE").ok().filter(|s| !s.is_empty());
    let Some(appimage_str) = appimage_env else {
        return Err(format!(
            "Downloaded v{} AppImage to {}. Package-installed (.deb) builds should be updated using the .deb release asset.",
            new_version,
            staged_exe.to_string_lossy()
        ));
    };

    let target = PathBuf::from(&appimage_str);
    let old_path = PathBuf::from(format!("{}.old", appimage_str));
    let _ = std::fs::remove_file(&old_path);

    std::fs::rename(&target, &old_path)
        .map_err(|e| format!("Could not move current AppImage for update: {}", e))?;
    if let Err(copy_err) = std::fs::copy(staged_exe, &target) {
        let _ = std::fs::rename(&old_path, &target);
        return Err(format!("Could not install updated AppImage: {}", copy_err));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o755));
    }
    let _ = std::fs::remove_file(staged_exe);

    crate::win_utils::release_single_instance_mutex();
    std::process::Command::new(&target)
        .spawn()
        .map_err(|e| format!("Updated AppImage installed, but relaunch failed: {}", e))?;
    Ok(())
}

/// Cleans up any leftover `.old` binary created by a previous in-place self-update.
/// Retries briefly in the background in case the previous process is still finishing exit.
pub fn cleanup_old_binary() {
    #[cfg(windows)]
    let old_path = std::env::current_exe()
        .ok()
        .map(|p| p.with_extension("exe.old"));
    #[cfg(not(windows))]
    let old_path = std::env::var("APPIMAGE")
        .ok()
        .filter(|s| !s.is_empty())
        .map(|s| PathBuf::from(format!("{}.old", s)));

    if let Some(old_exe) = old_path {
        if old_exe.exists() {
            std::thread::spawn(move || {
                for _ in 0..10 {
                    if std::fs::remove_file(&old_exe).is_ok() || !old_exe.exists() {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(300));
                }
            });
        }
    }
}
