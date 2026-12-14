#[cfg(windows)]
use crate::models::RegistryBackupEntry;
use std::path::Path;
#[cfg(windows)]
use std::sync::atomic::{AtomicIsize, Ordering};
#[cfg(unix)]
use std::sync::atomic::{AtomicI32, Ordering};
use std::time::Duration;

#[cfg(windows)]
static SINGLE_INSTANCE_MUTEX: AtomicIsize = AtomicIsize::new(0);
#[cfg(unix)]
static SINGLE_INSTANCE_LOCK_FD: AtomicI32 = AtomicI32::new(-1);

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub struct ExecOutput {
    pub ok: bool,
    pub stdout: String,
    pub stderr: String,
}

/// Runs a native Windows executable with CREATE_NO_WINDOW (zero console flash) and a timeout.
pub async fn run_exe(program: &str, args: &[&str], timeout_ms: u64) -> ExecOutput {
    let mut cmd = tokio::process::Command::new(program);
    cmd.args(args);
    cmd.kill_on_drop(true);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let fut = cmd.output();
    match tokio::time::timeout(Duration::from_millis(timeout_ms), fut).await {
        Ok(Ok(out)) => ExecOutput {
            ok: out.status.success(),
            stdout: String::from_utf8_lossy(&out.stdout).trim().to_string(),
            stderr: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        },
        Ok(Err(e)) => ExecOutput {
            ok: false,
            stdout: String::new(),
            stderr: e.to_string(),
        },
        Err(_) => ExecOutput {
            ok: false,
            stdout: String::new(),
            stderr: "Command timed out".to_string(),
        },
    }
}

/// Synchronous executable run (for emergency shutdown restore).
pub fn run_exe_sync(program: &str, args: &[&str]) -> bool {
    let mut cmd = std::process::Command::new(program);
    cmd.args(args);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd.status().map(|s| s.success()).unwrap_or(false)
}

/// Instant native Win32 check (< 0.1 ms, zero subprocess spawning).
#[cfg(windows)]
pub fn is_administrator() -> bool {
    unsafe { windows_sys::Win32::UI::Shell::IsUserAnAdmin() != 0 }
}

#[cfg(unix)]
pub fn is_administrator() -> bool {
    unsafe { libc::geteuid() == 0 }
}

#[cfg(all(not(windows), not(unix)))]
pub fn is_administrator() -> bool {
    false
}

/// Native Win32 Registry operations via `winreg` (< 0.2 ms each, zero `reg.exe` spawns).
#[cfg(windows)]
fn split_hive(key_path: &str) -> Option<(winreg::HKEY, &str)> {
    let (hive_str, sub) = key_path.split_once('\\')?;
    let hive = match hive_str.to_uppercase().as_str() {
        "HKCU" | "HKEY_CURRENT_USER" => winreg::enums::HKEY_CURRENT_USER,
        "HKLM" | "HKEY_LOCAL_MACHINE" => winreg::enums::HKEY_LOCAL_MACHINE,
        _ => return None,
    };
    Some((hive, sub))
}

#[cfg(windows)]
pub fn query_registry_value(key_path: &str, value_name: &str) -> RegistryBackupEntry {
    use winreg::{enums::RegType, RegKey};

    let not_found = RegistryBackupEntry {
        key_path: key_path.to_string(),
        value_name: value_name.to_string(),
        existed: false,
        value_type: None,
        value_data: None,
    };

    let Some((hive, sub)) = split_hive(key_path) else {
        return not_found;
    };

    let root = RegKey::predef(hive);
    let Ok(key) = root.open_subkey(sub) else {
        return not_found;
    };

    match key.get_raw_value(value_name) {
        Ok(raw) => match raw.vtype {
            RegType::REG_DWORD => {
                let val: u32 = key.get_value(value_name).unwrap_or(0);
                RegistryBackupEntry {
                    key_path: key_path.to_string(),
                    value_name: value_name.to_string(),
                    existed: true,
                    value_type: Some("REG_DWORD".to_string()),
                    value_data: Some(val.to_string()),
                }
            }
            _ => {
                let val: String = key.get_value(value_name).unwrap_or_default();
                RegistryBackupEntry {
                    key_path: key_path.to_string(),
                    value_name: value_name.to_string(),
                    existed: true,
                    value_type: Some("REG_SZ".to_string()),
                    value_data: Some(val),
                }
            }
        },
        Err(_) => not_found,
    }
}

#[cfg(windows)]
pub fn set_registry_sz(key_path: &str, value_name: &str, data: &str) -> bool {
    use winreg::RegKey;
    let Some((hive, sub)) = split_hive(key_path) else {
        return false;
    };
    let root = RegKey::predef(hive);
    let Ok((key, _)) = root.create_subkey(sub) else {
        return false;
    };
    key.set_value(value_name, &data).is_ok()
}

#[cfg(windows)]
pub fn set_registry_dword(key_path: &str, value_name: &str, data: u32) -> bool {
    use winreg::RegKey;
    let Some((hive, sub)) = split_hive(key_path) else {
        return false;
    };
    let root = RegKey::predef(hive);
    let Ok((key, _)) = root.create_subkey(sub) else {
        return false;
    };
    key.set_value(value_name, &data).is_ok()
}

#[cfg(windows)]
pub fn delete_registry_value(key_path: &str, value_name: &str) -> bool {
    use winreg::{enums::KEY_SET_VALUE, RegKey};
    let Some((hive, sub)) = split_hive(key_path) else {
        return false;
    };
    let root = RegKey::predef(hive);
    let Ok(key) = root.open_subkey_with_flags(sub, KEY_SET_VALUE) else {
        return true;
    };
    let _ = key.delete_value(value_name);
    true
}

#[cfg(windows)]
pub fn restore_registry_entry(entry: &RegistryBackupEntry) -> bool {
    if !entry.existed {
        return delete_registry_value(&entry.key_path, &entry.value_name);
    }
    let val_type = entry.value_type.as_deref().unwrap_or("REG_SZ");
    let data = entry.value_data.as_deref().unwrap_or("");
    if val_type == "REG_DWORD" {
        let num = data.parse::<u32>().unwrap_or(0);
        set_registry_dword(&entry.key_path, &entry.value_name, num)
    } else {
        set_registry_sz(&entry.key_path, &entry.value_name, data)
    }
}

/// Launches the current executable elevated via Windows UAC (`runas`).
#[cfg(windows)]
pub fn relaunch_as_admin() -> Result<(), String> {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let work_dir = exe
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or_else(|| std::path::PathBuf::from("."));
    let verb: Vec<u16> = OsStr::new("runas").encode_wide().chain(Some(0)).collect();
    let file: Vec<u16> = exe.as_os_str().encode_wide().chain(Some(0)).collect();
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
        return Err("UAC elevation cancelled or failed.".to_string());
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn find_desktop_user_xauthority() -> Option<String> {
    if let Ok(xa) = std::env::var("XAUTHORITY") {
        if !xa.trim().is_empty() && Path::new(&xa).is_file() {
            return Some(xa);
        }
    }
    let uid = unsafe { libc::getuid() };
    let run_dir = format!("/run/user/{}", uid);
    if let Ok(entries) = std::fs::read_dir(&run_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with(".mutter-Xwaylandauth")
                || name.starts_with("xauth_")
                || name == "Xauthority"
            {
                let p = entry.path();
                if p.is_file() {
                    return Some(p.to_string_lossy().to_string());
                }
            }
        }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    [
        format!("{}/gdm/Xauthority", run_dir),
        format!("{}/.Xauthority", home),
    ]
    .into_iter()
    .find(|candidate| Path::new(candidate).is_file())
}

/// Launches the current executable elevated via Polkit (`pkexec`) with:
/// - Auto-discovered `XAUTHORITY` + `xhost +SI:localuser:root` (works on X11, XWayland & Wayland)
/// - Real file-backed stderr (ZERO `SIGPIPE` when parent exits after handoff!)
/// - Preserves Polkit login session (no `setsid()` breaking Polkit agent)
/// - WebKitGTK root/sandbox/DMA-BUF safety env vars (prevents bwrap/EGL SIGSEGV)
/// - User config & Desktop path preservation (`GEOSHIELD_USER_CONFIG_HOME`, `GEOSHIELD_USER_DESKTOP`)
/// - Unique per-attempt post-GTK ready handshake (`GEOSHIELD_READY_STAMP`) so Cancel/GTK errors
///   NEVER crash or close the running non-root window!
#[cfg(target_os = "linux")]
pub async fn relaunch_as_admin_async() -> Result<(), String> {
    use std::fs::OpenOptions;
    use std::os::unix::fs::PermissionsExt;
    use std::process::{Command, Stdio};

    let has_pkexec = Path::new("/usr/bin/pkexec").exists()
        || Command::new("which")
            .arg("pkexec")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
    if !has_pkexec {
        return Err(
            "pkexec (Polkit) is not installed. Run GeoShield from terminal: sudo geoshield"
                .to_string(),
        );
    }

    let appimage = std::env::var("APPIMAGE").ok().filter(|s| !s.is_empty());
    let exe = appimage
        .as_ref()
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
        .ok_or_else(|| "Unable to determine executable path.".to_string())?;

    let nonce = format!(
        "{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_millis()
    );
    let ready_stamp = format!("/tmp/geoshield-ready-{}", nonce);
    let err_log_path = format!("/tmp/geoshield-elevate-{}.err", nonce);
    let _ = std::fs::remove_file(&ready_stamp);
    let _ = std::fs::remove_file(&err_log_path);

    let display = std::env::var("DISPLAY").ok().filter(|s| !s.trim().is_empty());
    let xauth = find_desktop_user_xauthority();
    if display.is_some() {
        // Grant local root access to current X11/XWayland display (if xhost is installed)
        let _ = Command::new("xhost")
            .arg("+SI:localuser:root")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    let mut args: Vec<String> = vec!["env".to_string()];
    if let Some(ref d) = display {
        args.push(format!("DISPLAY={}", d));
        args.push("GDK_BACKEND=x11".to_string());
    } else if let Ok(wd) = std::env::var("WAYLAND_DISPLAY") {
        if !wd.is_empty() {
            args.push(format!("WAYLAND_DISPLAY={}", wd));
        }
        if let Ok(rt) = std::env::var("XDG_RUNTIME_DIR") {
            if !rt.is_empty() {
                args.push(format!("XDG_RUNTIME_DIR={}", rt));
            }
        }
    }

    if let Some(ref xa) = xauth {
        args.push(format!("XAUTHORITY={}", xa));
    }
    for var in ["XDG_CURRENT_DESKTOP", "LANG"] {
        if let Ok(val) = std::env::var(var) {
            if !val.is_empty() {
                args.push(format!("{}={}", var, val));
            }
        }
    }

    // Preserve the desktop user's config, Desktop, and username across root elevation
    if let Some(cfg) = dirs::config_dir() {
        args.push(format!("GEOSHIELD_USER_CONFIG_HOME={}", cfg.to_string_lossy()));
    }
    if let Some(desk) = dirs::desktop_dir() {
        args.push(format!("GEOSHIELD_USER_DESKTOP={}", desk.to_string_lossy()));
    }
    if let Ok(user) = std::env::var("USER") {
        if !user.is_empty() {
            args.push(format!("GEOSHIELD_ORIG_USER={}", user));
        }
    }
    if let Ok(dbus) = std::env::var("DBUS_SESSION_BUS_ADDRESS") {
        if !dbus.is_empty() {
            args.push(format!("GEOSHIELD_ORIG_DBUS={}", dbus));
        }
    }

    // Unique post-GTK readiness handshake stamp
    args.push(format!("GEOSHIELD_READY_STAMP={}", ready_stamp));

    // WebKitGTK root/sandbox/DMA-BUF crash guards
    args.push("WEBKIT_DISABLE_DMABUF_RENDERER=1".to_string());
    args.push("WEBKIT_DISABLE_COMPOSITING_MODE=1".to_string());
    args.push("WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS=1".to_string());
    args.push("NO_AT_BRIDGE=1".to_string());
    if appimage.is_some() {
        args.push("APPIMAGE_EXTRACT_AND_RUN=1".to_string());
    }

    args.push(exe.to_string_lossy().to_string());

    // Redirect stderr to a real file (NEVER a pipe!) so when parent exits after handoff,
    // GTK/Fontconfig warnings NEVER kill the elevated child with SIGPIPE!
    let stderr_io = match OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&err_log_path)
    {
        Ok(f) => {
            let _ = std::fs::set_permissions(&err_log_path, std::fs::Permissions::from_mode(0o666));
            Stdio::from(f)
        }
        Err(_) => Stdio::null(),
    };

    let mut child = Command::new("pkexec")
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(stderr_io)
        .spawn()
        .map_err(|e| format!("Failed to start pkexec: {}", e))?;

    // Wait until EITHER the elevated GeoShield's GTK window initializes cleanly OR pkexec exits
    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while std::time::Instant::now() < deadline {
        if Path::new(&ready_stamp).exists() {
            // Brief settle pause so the new root window is mapped on screen before we close
            tokio::time::sleep(Duration::from_millis(250)).await;
            return Ok(());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                let err_detail = std::fs::read_to_string(&err_log_path)
                    .unwrap_or_default()
                    .lines()
                    .filter(|l| {
                        let lo = l.to_lowercase();
                        !lo.contains("fontconfig warning") && !lo.contains("atk-bridge")
                    })
                    .take(3)
                    .collect::<Vec<_>>()
                    .join(" | ");
                let _ = std::fs::remove_file(&err_log_path);
                let _ = std::fs::remove_file(&ready_stamp);

                if status.success() {
                    return Ok(());
                }
                let code = status.code().unwrap_or(-1);
                if code == 126 {
                    return Err("Elevation cancelled by user.".to_string());
                }
                if !err_detail.is_empty() {
                    return Err(format!("Elevation failed (exit {}): {}", code, err_detail));
                }
                return Err(format!(
                    "pkexec failed (exit {}). You can also run from terminal: sudo {}",
                    code,
                    exe.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("geoshield")
                ));
            }
            Ok(None) => {
                tokio::time::sleep(Duration::from_millis(150)).await;
            }
            Err(e) => {
                return Err(format!("Failed checking pkexec status: {}", e));
            }
        }
    }

    Err("Timed out waiting for elevated GeoShield window to start.".to_string())
}

/// Signals to the non-root launcher that the elevated window is initialized and ready.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub fn signal_unix_root_ready() {
    if is_administrator() {
        if let Ok(stamp) = std::env::var("GEOSHIELD_READY_STAMP") {
            if stamp.starts_with("/tmp/geoshield-ready-") {
                let _ = std::fs::write(&stamp, "ready\n");
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&stamp, std::fs::Permissions::from_mode(0o644));
            }
        }
    }
}

/// Launches the current executable elevated on macOS via native AppleScript admin dialog (`osascript`).
#[cfg(target_os = "macos")]
pub async fn relaunch_as_admin_async() -> Result<(), String> {
    use std::process::{Command, Stdio};

    let exe = std::env::current_exe()
        .map_err(|e| format!("Unable to determine executable path: {}", e))?;
    let exe_str = exe.to_string_lossy().to_string();

    let nonce = format!(
        "{}-{}",
        std::process::id(),
        chrono::Utc::now().timestamp_millis()
    );
    let ready_stamp = format!("/tmp/geoshield-ready-{}", nonce);
    let _ = std::fs::remove_file(&ready_stamp);

    let sh_quote = |s: &str| format!("'{}'", s.replace('\'', "'\\''"));
    let mut env_parts: Vec<String> = vec![format!("GEOSHIELD_READY_STAMP={}", sh_quote(&ready_stamp))];
    if let Some(cfg) = dirs::config_dir() {
        env_parts.push(format!(
            "GEOSHIELD_USER_CONFIG_HOME={}",
            sh_quote(&cfg.to_string_lossy())
        ));
    }
    if let Some(desk) = dirs::desktop_dir() {
        env_parts.push(format!(
            "GEOSHIELD_USER_DESKTOP={}",
            sh_quote(&desk.to_string_lossy())
        ));
    }
    if let Some(home) = dirs::home_dir() {
        env_parts.push(format!(
            "GEOSHIELD_USER_HOME={}",
            sh_quote(&home.to_string_lossy())
        ));
    }
    if let Ok(user) = std::env::var("USER") {
        if !user.is_empty() {
            env_parts.push(format!("GEOSHIELD_ORIG_USER={}", sh_quote(&user)));
        }
    }

    let shell_cmd = format!(
        "nohup env {} {} >/dev/null 2>&1 &",
        env_parts.join(" "),
        sh_quote(&exe_str)
    );
    let escaped_apple = shell_cmd.replace('\\', "\\\\").replace('"', "\\\"");
    let script = format!(
        "do shell script \"{}\" with administrator privileges",
        escaped_apple
    );

    let mut child = Command::new("osascript")
        .args(["-e", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to start osascript: {}", e))?;

    let deadline = std::time::Instant::now() + Duration::from_secs(60);
    while std::time::Instant::now() < deadline {
        if Path::new(&ready_stamp).exists() {
            tokio::time::sleep(Duration::from_millis(250)).await;
            return Ok(());
        }
        match child.try_wait() {
            Ok(Some(status)) => {
                if status.success() {
                    // osascript returned immediately because of `nohup ... &`; give elevated app up to 5s to signal ready
                    for _ in 0..30 {
                        if Path::new(&ready_stamp).exists() {
                            return Ok(());
                        }
                        tokio::time::sleep(Duration::from_millis(150)).await;
                    }
                    return Ok(());
                }
                let _ = std::fs::remove_file(&ready_stamp);
                return Err("Administrator authorization was cancelled.".to_string());
            }
            Ok(None) => {
                tokio::time::sleep(Duration::from_millis(150)).await;
            }
            Err(e) => {
                return Err(format!("Failed checking osascript status: {}", e));
            }
        }
    }

    Err("Timed out waiting for elevated GeoShield window to start.".to_string())
}

#[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
pub fn relaunch_as_admin() -> Result<(), String> {
    Err("Admin elevation is not supported on this OS.".to_string())
}

#[cfg(target_os = "linux")]
fn spawn_linux_xdg_open(target: &Path) -> Result<(), String> {
    // When running elevated via pkexec, run xdg-open as the original desktop user if available
    if is_administrator() {
        if let Ok(orig_user) = std::env::var("GEOSHIELD_ORIG_USER") {
            if !orig_user.is_empty()
                && orig_user
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c))
            {
                let mut cmd = std::process::Command::new("runuser");
                cmd.args(["-u", &orig_user, "--", "env"]);
                if let Ok(d) = std::env::var("DISPLAY") {
                    if !d.is_empty() {
                        cmd.arg(format!("DISPLAY={}", d));
                    }
                }
                if let Ok(dbus) = std::env::var("GEOSHIELD_ORIG_DBUS") {
                    if !dbus.is_empty() {
                        cmd.arg(format!("DBUS_SESSION_BUS_ADDRESS={}", dbus));
                    }
                }
                cmd.arg("xdg-open").arg(target);
                if cmd.spawn().is_ok() {
                    return Ok(());
                }
            }
        }
    }
    std::process::Command::new("xdg-open")
        .arg(target)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}

/// Opens a folder in the OS file manager (Windows Explorer / macOS Finder / Linux xdg-open).
pub fn open_folder(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        let mut cmd = std::process::Command::new("explorer.exe");
        cmd.arg(path);
        cmd.spawn().map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(target_os = "linux")]
    {
        spawn_linux_xdg_open(path)
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
    {
        let _ = path;
        Err("Not supported on this OS".to_string())
    }
}

/// Highlights an exported file in Windows Explorer (`/select,`), macOS Finder (`open -R`), or opens its folder on Linux.
pub fn reveal_file(path: &Path) {
    #[cfg(windows)]
    {
        let arg = format!("/select,{}", path.to_string_lossy());
        let _ = std::process::Command::new("explorer.exe").arg(arg).spawn();
    }
    #[cfg(target_os = "linux")]
    {
        if let Some(parent) = path.parent() {
            let _ = spawn_linux_xdg_open(parent);
        }
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn();
    }
    #[cfg(all(not(windows), not(target_os = "linux"), not(target_os = "macos")))]
    {
        let _ = path;
    }
}

#[cfg(windows)]
pub fn escape_ps_single_quoted(val: &str) -> String {
    val.replace('\'', "''")
}

/// Acquires a Windows named mutex to ensure single-instance execution.
/// Returns true if this process is the primary instance, false if another GeoShield is already running.
#[cfg(windows)]
pub fn acquire_single_instance_mutex() -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS};
    use windows_sys::Win32::System::Threading::CreateMutexW;

    let name: Vec<u16> = OsStr::new("Local\\GeoShield_Tauri_SingleInstance_v2")
        .encode_wide()
        .chain(Some(0))
        .collect();

    unsafe {
        let handle = CreateMutexW(std::ptr::null(), 1, name.as_ptr());
        if handle.is_null() {
            return true;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            CloseHandle(handle);
            return false;
        }
        SINGLE_INSTANCE_MUTEX.store(handle as isize, Ordering::SeqCst);
        true
    }
}

#[cfg(windows)]
pub fn release_single_instance_mutex() {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    let h = SINGLE_INSTANCE_MUTEX.swap(0, Ordering::SeqCst);
    if h != 0 {
        unsafe {
            CloseHandle(h as HANDLE);
        }
    }
}

#[cfg(unix)]
pub fn acquire_single_instance_mutex() -> bool {
    use std::ffi::CString;
    // Use a consistent world-writable /tmp lock path so switching between normal user
    // and root (pkexec) never causes EACCES or mismatched XDG_RUNTIME_DIR lock paths!
    let lock_path = "/tmp/geoshield-single-instance.lock";
    let Ok(cpath) = CString::new(lock_path) else {
        return true;
    };
    unsafe {
        let fd = libc::open(cpath.as_ptr(), libc::O_CREAT | libc::O_RDWR, 0o666);
        if fd < 0 {
            return true;
        }
        let _ = libc::fchmod(fd, 0o666);
        if libc::flock(fd, libc::LOCK_EX | libc::LOCK_NB) != 0 {
            libc::close(fd);
            return false;
        }
        SINGLE_INSTANCE_LOCK_FD.store(fd, Ordering::SeqCst);
        true
    }
}

#[cfg(unix)]
pub fn release_single_instance_mutex() {
    let fd = SINGLE_INSTANCE_LOCK_FD.swap(-1, Ordering::SeqCst);
    if fd >= 0 {
        unsafe {
            let _ = libc::flock(fd, libc::LOCK_UN);
            libc::close(fd);
        }
    }
}

#[cfg(all(not(windows), not(unix)))]
pub fn acquire_single_instance_mutex() -> bool {
    true
}

#[cfg(all(not(windows), not(unix)))]
pub fn release_single_instance_mutex() {}

/// Broadcasts `WM_SETTINGCHANGE` ("intl") so Windows shell, system apps, and browsers
/// immediately reload updated timezone, GeoID, and locale settings.
#[cfg(windows)]
pub fn broadcast_intl_change() {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendNotifyMessageW, HWND_BROADCAST, WM_SETTINGCHANGE,
    };
    let intl: Vec<u16> = OsStr::new("intl").encode_wide().chain(Some(0)).collect();
    unsafe {
        SendNotifyMessageW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, intl.as_ptr() as isize);
    }
}
