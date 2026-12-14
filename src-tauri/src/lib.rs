mod bridge;
mod coordinator;
mod geo_data;
mod geoip;
mod logger;
mod models;
mod presets;
#[cfg(windows)]
mod protections;
#[cfg(target_os = "linux")]
#[path = "protections_linux.rs"]
mod protections;
#[cfg(target_os = "macos")]
#[path = "protections_macos.rs"]
mod protections;
mod recovery;
mod stun;
mod timezone;
mod updater;
mod vpn_detector;
mod win_utils;

use coordinator::Coordinator;
use models::{ActionResult, DashboardState, ManualOverrideConfig, ProtectionProfile};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, RunEvent, State, WindowEvent};

static GLOBAL_COORDINATOR: OnceLock<Arc<Coordinator>> = OnceLock::new();
static TRAY_AVAILABLE: AtomicBool = AtomicBool::new(false);

#[cfg(windows)]
unsafe extern "system" fn console_ctrl_handler(ctrl_type: u32) -> i32 {
    use windows_sys::Win32::System::Console::{
        CTRL_CLOSE_EVENT, CTRL_LOGOFF_EVENT, CTRL_SHUTDOWN_EVENT,
    };
    if matches!(
        ctrl_type,
        CTRL_CLOSE_EVENT | CTRL_LOGOFF_EVENT | CTRL_SHUTDOWN_EVENT
    ) {
        if let Some(coord) = GLOBAL_COORDINATOR.get() {
            coord.restore_sync_for_shutdown();
        }
    }
    0
}

#[cfg(windows)]
fn register_windows_shutdown_handler() {
    unsafe {
        windows_sys::Win32::System::Console::SetConsoleCtrlHandler(
            Some(console_ctrl_handler),
            1,
        );
    }
}

#[cfg(unix)]
fn spawn_unix_shutdown_signal_listener(coord: Arc<Coordinator>, app: AppHandle) {
    tauri::async_runtime::spawn(async move {
        use tokio::signal::unix::{signal, SignalKind};
        let mut sigterm = signal(SignalKind::terminate()).ok();
        let mut sigint = signal(SignalKind::interrupt()).ok();

        let wait_term = async {
            if let Some(ref mut s) = sigterm {
                let _ = s.recv().await;
            } else {
                std::future::pending::<()>().await;
            }
        };
        let wait_int = async {
            if let Some(ref mut s) = sigint {
                let _ = s.recv().await;
            } else {
                std::future::pending::<()>().await;
            }
        };

        tokio::select! {
            _ = wait_term => {},
            _ = wait_int => {},
        }
        let _ = coord.restore_all_original_settings().await;
        app.exit(0);
    });
}

// ============================================================================
// Tauri v2 Commands (Exact 1:1 Parity with Renderer `window.geoShield` API)
// ============================================================================

#[tauri::command]
async fn get_state(coord: State<'_, Arc<Coordinator>>) -> Result<DashboardState, String> {
    Ok(coord.build_dashboard_state().await)
}

#[tauri::command]
async fn set_protection(
    coord: State<'_, Arc<Coordinator>>,
    enabled: bool,
) -> Result<ActionResult, String> {
    let res = coord.set_protection(enabled).await;
    if enabled {
        let c = Arc::clone(coord.inner());
        tauri::async_runtime::spawn(async move {
            let _ = c.run_leak_test().await;
        });
    }
    Ok(res)
}

#[tauri::command]
async fn refresh_all(
    coord: State<'_, Arc<Coordinator>>,
    apply_protections: Option<bool>,
) -> Result<ActionResult, String> {
    Ok(coord.refresh_all(apply_protections.unwrap_or(false)).await)
}

#[tauri::command]
async fn run_leak_test(coord: State<'_, Arc<Coordinator>>) -> Result<ActionResult, String> {
    Ok(coord.run_leak_test().await)
}

#[tauri::command]
async fn update_settings(
    coord: State<'_, Arc<Coordinator>>,
    partial: serde_json::Value,
) -> Result<ActionResult, String> {
    Ok(coord.update_settings(partial).await)
}

#[tauri::command]
async fn apply_manual_override(
    coord: State<'_, Arc<Coordinator>>,
    override_cfg: ManualOverrideConfig,
) -> Result<ActionResult, String> {
    Ok(coord.apply_manual_override(override_cfg).await)
}

#[tauri::command]
async fn run_profile(
    coord: State<'_, Arc<Coordinator>>,
    profile_id: String,
) -> Result<ActionResult, String> {
    let res = coord.run_profile(&profile_id).await;
    let c = Arc::clone(coord.inner());
    tauri::async_runtime::spawn(async move {
        let _ = c.run_leak_test().await;
    });
    Ok(res)
}

#[tauri::command]
async fn save_profile(
    coord: State<'_, Arc<Coordinator>>,
    profile: ProtectionProfile,
) -> Result<ActionResult, String> {
    Ok(coord.save_profile(profile).await)
}

#[tauri::command]
async fn delete_profile(
    coord: State<'_, Arc<Coordinator>>,
    profile_id: String,
) -> Result<ActionResult, String> {
    Ok(coord.delete_profile(&profile_id).await)
}

#[tauri::command]
async fn reorder_profiles(
    coord: State<'_, Arc<Coordinator>>,
    ordered_ids: Vec<String>,
) -> Result<ActionResult, String> {
    Ok(coord.reorder_profiles(ordered_ids).await)
}

#[tauri::command]
async fn unlock_kill_switch(coord: State<'_, Arc<Coordinator>>) -> Result<ActionResult, String> {
    Ok(coord.unlock_kill_switch().await)
}

#[tauri::command]
async fn check_updates(coord: State<'_, Arc<Coordinator>>) -> Result<ActionResult, String> {
    Ok(coord.check_updates().await)
}

#[tauri::command]
async fn install_update(coord: State<'_, Arc<Coordinator>>) -> Result<ActionResult, String> {
    Ok(coord.inner().install_update().await)
}

#[tauri::command]
async fn restore_original(coord: State<'_, Arc<Coordinator>>) -> Result<ActionResult, String> {
    Ok(coord.restore_all_original_settings().await)
}

#[tauri::command]
async fn relaunch_admin(
    app: AppHandle,
    coord: State<'_, Arc<Coordinator>>,
) -> Result<ActionResult, String> {
    if win_utils::is_administrator() {
        return Ok(ActionResult::ok("Already running as Administrator."));
    }

    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        // Stop bridge (freeing port 47821) & release single-instance lock BEFORE spawning root,
        // while keeping this window alive until the elevated window confirms readiness.
        // If user cancels elevation, seamlessly restore bridge + lock without crashing or closing!
        coord.pause_for_relaunch().await;
        win_utils::release_single_instance_mutex();
        match win_utils::relaunch_as_admin_async().await {
            Ok(_) => {
                app.exit(0);
                Ok(ActionResult::ok("Elevated instance started."))
            }
            Err(e) => {
                let _ = win_utils::acquire_single_instance_mutex();
                coord.resume_after_cancelled_relaunch().await;
                Ok(ActionResult::err(e))
            }
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        coord.restore_sync_for_shutdown();
        win_utils::release_single_instance_mutex();
        match win_utils::relaunch_as_admin() {
            Ok(_) => {
                app.exit(0);
                Ok(ActionResult::ok("Relaunching as Administrator..."))
            }
            Err(e) => {
                let _ = win_utils::acquire_single_instance_mutex();
                Ok(ActionResult::err(e))
            }
        }
    }
}

#[tauri::command]
async fn clear_logs(coord: State<'_, Arc<Coordinator>>) -> Result<(), String> {
    coord.clear_logs().await;
    Ok(())
}

#[tauri::command]
async fn export_logs(coord: State<'_, Arc<Coordinator>>) -> Result<ActionResult, String> {
    Ok(coord.export_logs().await)
}

#[tauri::command]
async fn open_companion_folder(app: AppHandle) -> Result<ActionResult, String> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(res_dir) = app.path().resource_dir() {
        candidates.push(res_dir.join("browser-companion"));
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("browser-companion"));
            candidates.push(dir.join("resources").join("browser-companion"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("browser-companion"));
        if let Some(parent) = cwd.parent() {
            candidates.push(parent.join("browser-companion"));
        }
    }

    for c in candidates {
        if c.exists() {
            return match win_utils::open_folder(&c) {
                Ok(_) => Ok(ActionResult::ok("Opened Browser Companion folder.")),
                Err(e) => Ok(ActionResult::err(e)),
            };
        }
    }

    Ok(ActionResult::err(
        "Browser companion folder not found next to GeoShield executable.",
    ))
}

#[tauri::command]
async fn window_minimize(app: AppHandle) -> Result<(), String> {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.minimize();
    }
    Ok(())
}

#[tauri::command]
async fn window_close(
    app: AppHandle,
    coord: State<'_, Arc<Coordinator>>,
) -> Result<(), String> {
    let minimize_to_tray = TRAY_AVAILABLE.load(Ordering::SeqCst)
        && coord.state.lock().await.settings.minimize_to_tray;
    if minimize_to_tray {
        if let Some(win) = app.get_webview_window("main") {
            let _ = win.hide();
        }
    } else {
        let _ = coord.restore_all_original_settings().await;
        app.exit(0);
    }
    Ok(())
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.unminimize();
        let _ = win.show();
        let _ = win.set_focus();
    }
}

fn load_app_icon(app: &AppHandle) -> Option<tauri::image::Image<'static>> {
    app.default_window_icon()
        .map(|i| tauri::image::Image::new_owned(i.rgba().to_vec(), i.width(), i.height()))
        .or_else(|| tauri::image::Image::from_bytes(include_bytes!("../icons/128x128.png")).ok())
}

fn setup_tray(app: &AppHandle, coord: Arc<Coordinator>) -> tauri::Result<()> {
    let show_item = MenuItem::with_id(app, "show", "Show GeoShield", true, None::<&str>)?;
    let toggle_item = MenuItem::with_id(app, "toggle", "Toggle Protection", true, None::<&str>)?;
    let leak_item = MenuItem::with_id(app, "leak", "Run Leak Test", true, None::<&str>)?;
    let sep = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit (Restore Defaults)", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&show_item, &toggle_item, &leak_item, &sep, &quit_item])?;

    let mut builder = TrayIconBuilder::with_id("geoshield-tray")
        .menu(&menu)
        .tooltip("GeoShield — Privacy & VPN Shield")
        .show_menu_on_left_click(false);

    if let Some(icon) = load_app_icon(app) {
        builder = builder.icon(icon);
    }
    #[cfg(target_os = "macos")]
    {
        // Render full-color GeoShield emblem in the macOS menu bar instead of monochrome mask
        builder = builder.icon_as_template(false);
    }

    let coord_menu = Arc::clone(&coord);
    builder
        .on_menu_event(move |app, event| match event.id.as_ref() {
            "show" => show_main_window(app),
            "toggle" => {
                let c = Arc::clone(&coord_menu);
                tauri::async_runtime::spawn(async move {
                    let enabled = { c.state.lock().await.settings.protection_enabled };
                    let _ = c.set_protection(!enabled).await;
                });
            }
            "leak" => {
                show_main_window(app);
                let c = Arc::clone(&coord_menu);
                tauri::async_runtime::spawn(async move {
                    let _ = c.run_leak_test().await;
                });
            }
            "quit" => {
                coord_menu.restore_sync_for_shutdown();
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(win) = app.get_webview_window("main") {
                    if win.is_visible().unwrap_or(false) {
                        let _ = win.hide();
                    } else {
                        show_main_window(app);
                    }
                }
            }
        })
        .build(app)?;

    Ok(())
}

pub fn run() {
    updater::cleanup_old_binary();

    if !win_utils::acquire_single_instance_mutex() {
        return;
    }

    let coord = Coordinator::new();
    let _ = GLOBAL_COORDINATOR.set(Arc::clone(&coord));

    #[cfg(windows)]
    register_windows_shutdown_handler();

    let coord_setup = Arc::clone(&coord);
    let coord_exit = Arc::clone(&coord);

    let app = tauri::Builder::default()
        .manage(coord)
        .invoke_handler(tauri::generate_handler![
            get_state,
            set_protection,
            refresh_all,
            run_leak_test,
            update_settings,
            apply_manual_override,
            run_profile,
            save_profile,
            delete_profile,
            reorder_profiles,
            unlock_kill_switch,
            check_updates,
            install_update,
            restore_original,
            relaunch_admin,
            clear_logs,
            export_logs,
            open_companion_folder,
            window_minimize,
            window_close
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                if let Some(coord) = GLOBAL_COORDINATOR.get() {
                    let minimize_to_tray = TRAY_AVAILABLE.load(Ordering::SeqCst)
                        && coord
                            .state
                            .try_lock()
                            .map(|s| s.settings.minimize_to_tray)
                            .unwrap_or(true);
                    if minimize_to_tray {
                        api.prevent_close();
                        let _ = window.hide();
                    } else {
                        coord.restore_sync_for_shutdown();
                    }
                }
            }
        })
        .setup(move |app| {
            let handle = app.handle().clone();
            // Ensure WebView zoom is 1.0 and fit window cleanly inside the monitor's logical work area.
            // Guard against Wayland/Linux returning 0x0 work_area before surface mapping!
            if let Some(win) = handle.get_webview_window("main") {
                if let Some(icon) = load_app_icon(&handle) {
                    let _ = win.set_icon(icon);
                }
                let _ = win.set_zoom(1.0);
                let (default_w, default_h) = (396.0_f64, 648.0_f64);
                if let Ok(Some(mon)) = win.current_monitor().or_else(|_| win.primary_monitor()) {
                    let scale = mon.scale_factor().max(1.0);
                    let work = mon.work_area();
                    let work_w = (work.size.width as f64) / scale;
                    let work_h = (work.size.height as f64) / scale;
                    // Only clamp down if the monitor reports a valid non-zero work area smaller than default
                    if work_w >= 420.0
                        && work_h >= 420.0
                        && (default_w > work_w - 24.0 || default_h > work_h - 44.0)
                    {
                        let target_w = default_w.min((work_w - 24.0).max(360.0));
                        let target_h = default_h.min((work_h - 44.0).max(500.0));
                        let _ = win.set_size(tauri::LogicalSize::new(target_w, target_h));
                    }
                    let _ = win.center();
                }
            }
            if setup_tray(&handle, Arc::clone(&coord_setup)).is_ok() {
                TRAY_AVAILABLE.store(true, Ordering::SeqCst);
            }
            // Signal non-root launcher ONLY AFTER native window has initialized cleanly!
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            win_utils::signal_unix_root_ready();
            #[cfg(unix)]
            spawn_unix_shutdown_signal_listener(Arc::clone(&coord_setup), handle.clone());
            let c = Arc::clone(&coord_setup);
            tauri::async_runtime::spawn(async move {
                c.set_app_handle(handle).await;
                c.initialize().await;
            });
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("Failed to build GeoShield Tauri application");

    app.run(move |_app_handle, event| {
        if let RunEvent::Exit = event {
            coord_exit.restore_sync_for_shutdown();
        }
    });
}

#[cfg(test)]
mod cross_platform_safety_tests {
    use std::path::Path;

    #[test]
    fn all_desktop_app_icons_exist_have_valid_headers_and_are_bundled() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let conf_text = std::fs::read_to_string(manifest_dir.join("tauri.conf.json"))
            .expect("tauri.conf.json must exist");
        let conf: serde_json::Value =
            serde_json::from_str(&conf_text).expect("tauri.conf.json must be valid JSON");

        let icons = conf["bundle"]["icon"]
            .as_array()
            .expect("bundle.icon must be an array");
        let icon_strs: Vec<&str> = icons.iter().filter_map(|v| v.as_str()).collect();

        // Every platform's required icon must be listed in tauri.conf.json
        for required in [
            "icons/32x32.png",
            "icons/64x64.png",
            "icons/128x128.png",
            "icons/128x128@2x.png",
            "icons/icon.png",
            "icons/icon.ico",
            "icons/icon.icns",
        ] {
            assert!(
                icon_strs.contains(&required),
                "Missing required desktop icon '{}' in tauri.conf.json bundle.icon",
                required
            );
            let full = manifest_dir.join(required);
            let bytes = std::fs::read(&full)
                .unwrap_or_else(|_| panic!("Icon file {:?} missing on disk", full));
            assert!(bytes.len() > 100, "Icon file {:?} is unexpectedly empty", full);

            if required.ends_with(".png") {
                assert_eq!(
                    &bytes[..8],
                    b"\x89PNG\r\n\x1a\n",
                    "Icon {:?} does not have valid PNG magic header",
                    full
                );
            } else if required.ends_with(".ico") {
                assert_eq!(
                    &bytes[..4],
                    &[0, 0, 1, 0],
                    "Icon {:?} does not have valid ICO magic header",
                    full
                );
            } else if required.ends_with(".icns") {
                assert_eq!(
                    &bytes[..4],
                    b"icns",
                    "Icon {:?} does not have valid macOS ICNS magic header",
                    full
                );
            }
        }
    }

    #[test]
    fn frontend_dist_assets_are_complete_and_prevent_blank_load() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .expect("project root");
        let dist = root.join("dist-ui");
        for asset in ["index.html", "app.js", "styles.css", "tauri-bridge.js", "logo.png"] {
            let p = dist.join(asset);
            let meta = std::fs::metadata(&p)
                .unwrap_or_else(|_| panic!("Missing built UI asset {:?} (run npm run build:ui)", p));
            assert!(meta.len() > 0, "Built UI asset {:?} is 0 bytes!", p);
        }
        let html = std::fs::read_to_string(dist.join("index.html")).unwrap();
        for needle in ["logo.png", "styles.css", "tauri-bridge.js", "app.js"] {
            assert!(
                html.contains(needle),
                "dist-ui/index.html is missing reference to '{}'",
                needle
            );
        }
    }

    #[test]
    fn all_three_os_backends_preserve_dns_resolution_and_avoid_global_lockout() {
        let src_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let win_src = std::fs::read_to_string(src_dir.join("protections.rs")).unwrap();
        let lin_src = std::fs::read_to_string(src_dir.join("protections_linux.rs")).unwrap();
        let mac_src = std::fs::read_to_string(src_dir.join("protections_macos.rs")).unwrap();

        for (label, src) in [("Windows", &win_src), ("Linux", &lin_src), ("macOS", &mac_src)] {
            assert!(
                src.contains("ECS_FREE_DOH_MODE: &str = \"automatic\""),
                "{} must use DoH mode 'automatic' (never 'secure' which breaks DNS!)",
                label
            );
            assert!(
                src.contains("FIREFOX_TRR_MODE: u32 = 2"),
                "{} must use Firefox TRR mode 2 (never mode 3 which breaks DNS!)",
                label
            );
            assert!(
                !src.contains("DefaultOutboundAction Block"),
                "{} must NEVER set global DefaultOutboundAction Block!",
                label
            );
        }

        // Verify Linux & macOS NEVER drop port 53 system-wide (prevents breaking normal OS/CLI/VPN DNS resolution!)
        let lin_code: String = lin_src
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .take_while(|l| !l.trim_start().starts_with("#[cfg(test)]"))
            .collect::<Vec<_>>()
            .join("\n");
        let mac_code: String = mac_src
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .take_while(|l| !l.trim_start().starts_with("#[cfg(test)]"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !lin_code.contains("dport 53"),
            "Linux nftables must NEVER block port 53 system-wide!"
        );
        assert!(
            !mac_code.contains("port 53"),
            "macOS pf must NEVER block port 53 system-wide!"
        );
        // Verify macOS never runs `pfctl -d` (which could interfere with OS firewall) and never edits /etc/pf.conf
        assert!(!mac_code.contains("\"-d\""));
        // Verify Linux autostart .desktop includes Icon=geoshield
        assert!(lin_code.contains("Icon=geoshield"));
    }

    #[tokio::test]
    async fn run_exe_timeout_prevents_hanging_on_stalled_subprocesses() {
        #[cfg(windows)]
        let res = crate::win_utils::run_exe(
            "powershell.exe",
            &["-NoProfile", "-Command", "Start-Sleep -Seconds 5"],
            150,
        )
        .await;
        #[cfg(unix)]
        let res = crate::win_utils::run_exe("sleep", &["5"], 150).await;

        assert!(!res.ok, "Stalled subprocess must time out rather than succeed");
        assert!(
            res.stderr.contains("timed out"),
            "Expected timeout error, got: {}",
            res.stderr
        );
    }

    #[test]
    fn all_builtin_location_presets_have_unique_ids_valid_coords_and_cldr_zones() {
        let presets = crate::presets::location_presets();
        assert!(presets.len() >= 50, "Expected >= 50 location presets");
        let mut seen = std::collections::HashSet::new();
        for p in presets {
            assert!(seen.insert(p.id.clone()), "Duplicate preset ID '{}'", p.id);
            assert!(
                p.latitude.is_finite() && (-90.0..=90.0).contains(&p.latitude),
                "Invalid latitude {} for preset {}",
                p.latitude,
                p.id
            );
            assert!(
                p.longitude.is_finite() && (-180.0..=180.0).contains(&p.longitude),
                "Invalid longitude {} for preset {}",
                p.longitude,
                p.id
            );
            assert_eq!(p.country_code.len(), 2, "Invalid ISO code for {}", p.id);
            assert!(p.locale.contains('-'), "Invalid BCP-47 locale for {}", p.id);
            assert!(
                crate::presets::iana_to_windows_timezone(&p.iana_timezone).is_some(),
                "Preset {} timezone '{}' missing from CLDR table",
                p.id,
                p.iana_timezone
            );
        }
    }
}
