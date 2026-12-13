#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// Discovers the desktop user's Xauthority cookie file when launched via `sudo`
/// (which strips `XAUTHORITY` and causes `Authorization required, but no authorization protocol specified`).
#[cfg(target_os = "linux")]
fn find_user_xauthority(uid: &str, home: &str) -> Option<String> {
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
    [
        format!("{}/gdm/Xauthority", run_dir),
        format!("{}/.Xauthority", home),
    ]
    .into_iter()
    .find(|candidate| std::path::Path::new(candidate).is_file())
}

/// Discovers an active X11 / XWayland display socket from `/tmp/.X11-unix/` if `DISPLAY` was stripped.
#[cfg(target_os = "linux")]
fn detect_active_x11_display() -> Option<String> {
    let mut displays: Vec<u32> = Vec::new();
    if let Ok(entries) = std::fs::read_dir("/tmp/.X11-unix") {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if let Some(num) = name.strip_prefix('X').and_then(|n| n.parse::<u32>().ok()) {
                displays.push(num);
            }
        }
    }
    displays.sort();
    displays.first().map(|n| format!(":{}", n))
}

/// Applies Linux WebKitGTK / Wayland / NVIDIA / `sudo` / `pkexec` crash guards BEFORE GTK or any
/// background thread initializes.
#[cfg(target_os = "linux")]
fn init_linux_webkit_guards() {
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    if std::env::var_os("NO_AT_BRIDGE").is_none() {
        std::env::set_var("NO_AT_BRIDGE", "1");
    }

    let is_root = unsafe { libc::geteuid() == 0 };
    if is_root {
        // Ignore SIGHUP so when the non-root launcher exits after handoff, the elevated
        // root GeoShield window is NEVER killed by terminal/session hangup!
        unsafe {
            libc::signal(libc::SIGHUP, libc::SIG_IGN);
        }
        if std::env::var_os("WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS").is_none() {
            std::env::set_var("WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS", "1");
        }
        if std::env::var_os("WEBKIT_DISABLE_COMPOSITING_MODE").is_none() {
            std::env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "1");
        }

        // If launched directly via `sudo ./GeoShield...` (without `-E`), auto-recover
        // DISPLAY, XAUTHORITY, user config dir, and grant xhost access so GTK never aborts!
        if let Ok(sudo_user) = std::env::var("SUDO_USER") {
            if !sudo_user.is_empty() && sudo_user != "root" {
                let sudo_uid = std::env::var("SUDO_UID").unwrap_or_else(|_| "1000".to_string());
                let user_home = format!("/home/{}", sudo_user);
                if std::env::var_os("GEOSHIELD_ORIG_USER").is_none() {
                    std::env::set_var("GEOSHIELD_ORIG_USER", &sudo_user);
                }
                if std::env::var_os("GEOSHIELD_USER_CONFIG_HOME").is_none() {
                    std::env::set_var("GEOSHIELD_USER_CONFIG_HOME", format!("{}/.config", user_home));
                }
                if std::env::var_os("GEOSHIELD_USER_DESKTOP").is_none() {
                    std::env::set_var("GEOSHIELD_USER_DESKTOP", format!("{}/Desktop", user_home));
                }

                let display = std::env::var("DISPLAY")
                    .ok()
                    .filter(|s| !s.trim().is_empty())
                    .or_else(detect_active_x11_display);
                if let Some(ref d) = display {
                    std::env::set_var("DISPLAY", d);
                }

                let xauth = std::env::var("XAUTHORITY")
                    .ok()
                    .filter(|s| !s.trim().is_empty() && std::path::Path::new(s).is_file())
                    .or_else(|| find_user_xauthority(&sudo_uid, &user_home));
                if let Some(ref xa) = xauth {
                    std::env::set_var("XAUTHORITY", xa);
                }

                // Also grant X11 localuser:root via the desktop user's session when DISPLAY exists
                if let Some(ref d) = display {
                    let mut cmd = std::process::Command::new("runuser");
                    cmd.args(["-u", &sudo_user, "--", "env", &format!("DISPLAY={}", d)]);
                    if let Some(ref xa) = xauth {
                        cmd.arg(format!("XAUTHORITY={}", xa));
                    }
                    cmd.args(["xhost", "+SI:localuser:root"])
                        .stdout(std::process::Stdio::null())
                        .stderr(std::process::Stdio::null());
                    let _ = cmd.status();
                }
            }
        }

        // Prefer X11/XWayland when running elevated so GTK never fails on Wayland root socket
        if std::env::var_os("GDK_BACKEND").is_none()
            && std::env::var("DISPLAY")
                .map(|d| !d.trim().is_empty())
                .unwrap_or(false)
        {
            std::env::set_var("GDK_BACKEND", "x11");
        }
    }
}

fn main() {
    #[cfg(target_os = "linux")]
    init_linux_webkit_guards();

    geoshield_lib::run()
}
