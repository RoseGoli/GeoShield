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

#[cfg(not(windows))]
pub fn query_registry_value(key_path: &str, value_name: &str) -> RegistryBackupEntry {
    RegistryBackupEntry {
        key_path: key_path.to_string(),
        value_name: value_name.to_string(),
        existed: false,
        value_type: None,
        value_data: None,
    }
}

#[cfg(not(windows))]
pub fn set_registry_sz(_key_path: &str, _value_name: &str, _data: &str) -> bool {
    false
}

#[cfg(not(windows))]
pub fn set_registry_dword(_key_path: &str, _value_name: &str, _data: u32) -> bool {
    false
}

#[cfg(not(windows))]
pub fn delete_registry_value(_key_path: &str, _value_name: &str) -> bool {
    false
}

#[cfg(not(windows))]
pub fn restore_registry_entry(_entry: &RegistryBackupEntry) -> bool {
    false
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

/// Launches the current executable elevated via Polkit (`pkexec`), preserving
/// X11 / Wayland display environment variables so the GUI window opens cleanly.
#[cfg(target_os = "linux")]
pub fn relaunch_as_admin() -> Result<(), String> {
    let exe = std::env::var("APPIMAGE")
        .ok()
        .filter(|s| !s.is_empty())
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::current_exe().ok())
        .ok_or_else(|| "Unable to determine executable path.".to_string())?;

    let mut args: Vec<String> = vec!["env".to_string()];
    for var in [
        "DISPLAY",
        "WAYLAND_DISPLAY",
        "XAUTHORITY",
        "XDG_RUNTIME_DIR",
        "DBUS_SESSION_BUS_ADDRESS",
        "XDG_CURRENT_DESKTOP",
    ] {
        if let Ok(val) = std::env::var(var) {
            if !val.is_empty() {
                args.push(format!("{}={}", var, val));
            }
        }
    }
    args.push(exe.to_string_lossy().to_string());

    std::process::Command::new("pkexec")
        .args(&args)
        .spawn()
        .map_err(|e| format!("Failed to elevate with pkexec: {}. Run with sudo or install polkit.", e))?;
    Ok(())
}

#[cfg(all(not(windows), not(target_os = "linux")))]
pub fn relaunch_as_admin() -> Result<(), String> {
    Err("Admin elevation is not supported on this OS.".to_string())
}

/// Opens a folder in the OS file manager (Windows Explorer / Linux xdg-open).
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
        let mut cmd = std::process::Command::new("xdg-open");
        cmd.arg(path);
        cmd.spawn().map_err(|e| e.to_string())?;
        Ok(())
    }
    #[cfg(all(not(windows), not(target_os = "linux")))]
    {
        let _ = path;
        Err("Not supported on this OS".to_string())
    }
}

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
    let lock_path = std::env::var("XDG_RUNTIME_DIR")
        .ok()
        .filter(|s| !s.is_empty())
        .map(|d| format!("{}/geoshield.lock", d))
        .unwrap_or_else(|| "/tmp/geoshield-single-instance.lock".to_string());

    let Ok(cpath) = CString::new(lock_path) else {
        return true;
    };
    unsafe {
        let fd = libc::open(cpath.as_ptr(), libc::O_CREAT | libc::O_RDWR, 0o600);
        if fd < 0 {
            return true;
        }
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

#[cfg(not(windows))]
pub fn broadcast_intl_change() {}
