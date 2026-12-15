use crate::bridge::LocalBridgeServer;
use crate::geoip::fetch_current_geo_ip;
use crate::logger::{redact_user_paths, RotatingFileLogger};
use crate::models::{
    default_profiles, ActionResult, ActiveLocationTarget, AppSettings, BridgeProfilePayload,
    DashboardState, GeoLocationInfo, LeakReport, LeakVectorStatus, LogEntry, LogSeverity,
    ManualOverrideConfig, ProtectionLevel, ProtectionProfile, SystemStateSnapshot, UpdateState,
    VpnStatus,
};
use crate::presets::{get_country_metadata, iana_to_windows_timezone, location_presets};
use crate::protections;
use crate::recovery::RecoveryScriptService;
use crate::stun::probe_stun_servers;
use crate::updater::{self, PendingRelease};
use crate::vpn_detector::{
    apply_transparent_vpn_overlay, collect_sanitized_interface_dump, detect_local_vpn_presence,
    detect_running_vpn_processes, detect_system_proxy_summary, detect_vpn_status,
    is_known_vpn_or_datacenter_isp, try_detect_vpn_status,
};
use crate::win_utils::is_administrator;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::{AppHandle, Emitter};
use tokio::sync::Mutex;

const MAX_LOGS: usize = 250;

pub struct InnerState {
    pub is_admin: bool,
    pub is_busy: bool,
    pub kill_switch_engaged: bool,
    pub kill_switch_reason: Option<String>,
    pub waiting_for_vpn: bool,
    pub update_state: UpdateState,
    pub pending_release: Option<PendingRelease>,
    pub settings: AppSettings,
    pub geo_ip: Option<GeoLocationInfo>,
    pub active_target: Option<ActiveLocationTarget>,
    pub vpn_status: VpnStatus,
    pub leak_report: LeakReport,
    pub snapshot: Option<SystemStateSnapshot>,
    pub logs: VecDeque<LogEntry>,
    pub last_vpn_connected: bool,
    pub last_vpn_ip: Option<String>,
    pub baseline_isp_geo: Option<GeoLocationInfo>,
    pub original_os_timezone: Option<String>,
    pub pending_geo_resync: bool,
    pub bridge: LocalBridgeServer,
    pub is_restoring_on_exit: bool,
}

pub struct Coordinator {
    pub data_dir: PathBuf,
    pub settings_path: PathBuf,
    pub snapshot_path: PathBuf,
    pub recovery: RecoveryScriptService,
    pub file_logger: std::sync::Mutex<RotatingFileLogger>,
    pub state: Mutex<InnerState>,
    pub ops_lock: Mutex<()>,
    pub app_handle: Mutex<Option<AppHandle>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeoResyncScope {
    None,
    LocationOnly,
}

impl Coordinator {
    pub fn new() -> Arc<Self> {
        let base_appdata = std::env::var("GEOSHIELD_USER_CONFIG_HOME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .or_else(dirs::config_dir)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("GeoShield")
            .join("GeoShieldData");
        Self::new_in_dir(base_appdata)
    }

    pub fn new_in_dir(base_appdata: PathBuf) -> Arc<Self> {
        let _ = std::fs::create_dir_all(&base_appdata);

        let settings_path = base_appdata.join("settings.json");
        let snapshot_path = base_appdata.join("original_snapshot.json");
        let settings = load_settings_file(&settings_path);
        let snapshot = load_snapshot_file(&snapshot_path);
        let is_admin = is_administrator();

        let initial_payload = BridgeProfilePayload {
            active: false,
            location_spoofing_enabled: settings.location_spoofing_enabled,
            timezone_spoofing_enabled: settings.timezone_spoofing_enabled,
            locale_sync_enabled: settings.locale_sync_enabled,
            webrtc_protection_enabled: settings.webrtc_protection_enabled,
            webrtc_strict_mode: settings.webrtc_strict_mode,
            latitude: None,
            longitude: None,
            accuracy_meters: 25,
            iana_timezone: None,
            country: None,
            country_code: None,
            city: None,
            locale: None,
            updated_at: chrono::Utc::now().to_rfc3339(),
        };

        let recovery = RecoveryScriptService::new(base_appdata.clone());
        let file_logger = RotatingFileLogger::new(&base_appdata);
        let inner = InnerState {
            is_admin,
            is_busy: false,
            kill_switch_engaged: false,
            kill_switch_reason: None,
            waiting_for_vpn: false,
            update_state: UpdateState::default(),
            pending_release: None,
            settings,
            geo_ip: None,
            active_target: None,
            vpn_status: VpnStatus::default(),
            leak_report: LeakReport::default(),
            snapshot,
            logs: VecDeque::with_capacity(MAX_LOGS),
            last_vpn_connected: false,
            last_vpn_ip: None,
            baseline_isp_geo: None,
            original_os_timezone: None,
            pending_geo_resync: false,
            bridge: LocalBridgeServer::new(initial_payload),
            is_restoring_on_exit: false,
        };

        Arc::new(Self {
            data_dir: base_appdata,
            settings_path,
            snapshot_path,
            recovery,
            file_logger: std::sync::Mutex::new(file_logger),
            state: Mutex::new(inner),
            ops_lock: Mutex::new(()),
            app_handle: Mutex::new(None),
        })
    }

    pub async fn set_app_handle(&self, handle: AppHandle) {
        let mut guard = self.app_handle.lock().await;
        *guard = Some(handle);
    }

    pub async fn add_log(&self, severity: LogSeverity, category: &str, message: impl Into<String>) {
        let msg = message.into();
        let entry = LogEntry {
            id: format!(
                "{}-{}",
                chrono::Utc::now().timestamp_millis(),
                rand::random::<u16>()
            ),
            timestamp: chrono::Utc::now().to_rfc3339(),
            severity,
            category: category.to_string(),
            message: msg,
        };

        if let Ok(logger) = self.file_logger.lock() {
            logger.append(&entry);
        }

        {
            let mut st = self.state.lock().await;
            if st.logs.len() >= MAX_LOGS {
                st.logs.pop_front();
            }
            st.logs.push_back(entry.clone());
        }

        if let Some(app) = self.app_handle.lock().await.as_ref() {
            let _ = app.emit("geoshield:log-added", &entry);
        }
    }

    pub async fn build_dashboard_state(&self) -> DashboardState {
        let st = self.state.lock().await;
        DashboardState {
            is_admin: st.is_admin,
            is_busy: st.is_busy,
            kill_switch_engaged: st.kill_switch_engaged,
            kill_switch_reason: st.kill_switch_reason.clone(),
            waiting_for_vpn: st.waiting_for_vpn,
            update_state: st.update_state.clone(),
            settings: st.settings.clone(),
            geo_ip: st.geo_ip.clone(),
            active_target: st.active_target.clone(),
            vpn_status: st.vpn_status.clone(),
            leak_report: st.leak_report.clone(),
            has_snapshot: st.snapshot.is_some(),
            bridge_running: st.bridge.is_running(),
            bridge_url: st.bridge.url(),
            logs: st.logs.iter().cloned().collect(),
            presets: location_presets(),
        }
    }

    pub async fn emit_state(&self) {
        let dashboard = self.build_dashboard_state().await;
        if let Some(app) = self.app_handle.lock().await.as_ref() {
            let _ = app.emit("geoshield:state-updated", &dashboard);
        }
    }

    async fn sync_bridge_payload(&self) {
        let (payload, bridge_enabled, port) = {
            let st = self.state.lock().await;
            let active = st.settings.protection_enabled && st.active_target.is_some();
            let t = st.active_target.as_ref();
            let p = BridgeProfilePayload {
                active,
                location_spoofing_enabled: st.settings.location_spoofing_enabled,
                timezone_spoofing_enabled: st.settings.timezone_spoofing_enabled,
                locale_sync_enabled: st.settings.locale_sync_enabled,
                webrtc_protection_enabled: st.settings.webrtc_protection_enabled,
                webrtc_strict_mode: st.settings.webrtc_strict_mode,
                latitude: t.map(|x| x.latitude),
                longitude: t.map(|x| x.longitude),
                accuracy_meters: 25,
                iana_timezone: t.map(|x| x.iana_timezone.clone()),
                country: t.map(|x| x.country.clone()),
                country_code: t.map(|x| x.country_code.clone()),
                city: t.map(|x| x.city.clone()),
                locale: t.map(|x| x.locale.clone()),
                updated_at: chrono::Utc::now().to_rfc3339(),
            };
            (p, st.settings.local_bridge_enabled, st.settings.local_bridge_port)
        };

        let mut st = self.state.lock().await;
        st.bridge.update_payload(payload).await;
        if bridge_enabled {
            if !st.bridge.is_running() {
                st.bridge.start(port).await;
            }
        } else if st.bridge.is_running() {
            st.bridge.stop();
        }
    }

    fn save_settings_sync(&self, settings: &AppSettings) {
        let _ = std::fs::create_dir_all(&self.data_dir);
        if let Ok(json) = serde_json::to_string_pretty(settings) {
            let tmp = self.settings_path.with_extension("json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(&tmp, &self.settings_path);
            }
        }
    }

    fn save_snapshot_sync(&self, snapshot: &SystemStateSnapshot) {
        let _ = std::fs::create_dir_all(&self.data_dir);
        if let Ok(json) = serde_json::to_string_pretty(snapshot) {
            let tmp = self.snapshot_path.with_extension("json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(&tmp, &self.snapshot_path);
            }
        }
    }

    fn clear_snapshot_sync(&self) {
        let _ = std::fs::remove_file(&self.snapshot_path);
    }

    async fn ensure_snapshot(&self) -> SystemStateSnapshot {
        {
            let st = self.state.lock().await;
            if let Some(ref snap) = st.snapshot {
                return snap.clone();
            }
        }

        let orig_tz = protections::get_current_windows_timezone().await;
        let orig_geo = protections::get_current_geo_id();
        let orig_loc = protections::get_current_locale();

        let snap = SystemStateSnapshot {
            captured_at: chrono::Utc::now().to_rfc3339(),
            original_windows_timezone: if orig_tz != "Unknown" {
                Some(orig_tz)
            } else {
                None
            },
            original_geo_id: orig_geo,
            original_locale: orig_loc,
            registry_backups: Vec::new(),
            created_firewall_rules: Vec::new(),
        };

        self.save_snapshot_sync(&snap);
        {
            let mut st = self.state.lock().await;
            st.snapshot = Some(snap.clone());
        }
        snap
    }

    fn resolve_target(
        settings: &AppSettings,
        geo_ip: Option<&GeoLocationInfo>,
    ) -> Option<ActiveLocationTarget> {
        if settings.auto_mode {
            let geo = geo_ip?;
            let meta = get_country_metadata(&geo.country_code);
            let raw_win_tz = geo
                .windows_timezone
                .clone()
                .or_else(|| iana_to_windows_timezone(&geo.iana_timezone).map(|s| s.to_string()))
                .unwrap_or_default();
            let offset_hint = if geo.utc_offset.trim().is_empty() {
                None
            } else {
                Some(geo.utc_offset.as_str())
            };
            let win_tz = crate::timezone::resolve_best_installed_timezone(&raw_win_tz, offset_hint);
            Some(ActiveLocationTarget {
                source: "vpn-auto".to_string(),
                country: geo.country.clone(),
                country_code: geo.country_code.clone(),
                city: geo.city.clone(),
                latitude: geo.latitude,
                longitude: geo.longitude,
                iana_timezone: geo.iana_timezone.clone(),
                windows_timezone: win_tz,
                locale: meta.locale.to_string(),
                windows_geo_id: meta.windows_geo_id,
            })
        } else {
            let m = &settings.manual_override;
            let meta = get_country_metadata(&m.country_code);
            let raw_win_tz = iana_to_windows_timezone(&m.iana_timezone).unwrap_or("UTC");
            let win_tz = crate::timezone::resolve_best_installed_timezone(raw_win_tz, None);
            let source = if m.preset_id.is_some() {
                "manual-preset"
            } else {
                "manual-custom"
            };
            Some(ActiveLocationTarget {
                source: source.to_string(),
                country: m.country.clone(),
                country_code: m.country_code.clone(),
                city: m.city.clone(),
                latitude: m.latitude,
                longitude: m.longitude,
                iana_timezone: m.iana_timezone.clone(),
                windows_timezone: win_tz,
                locale: if m.locale.is_empty() {
                    meta.locale.to_string()
                } else {
                    m.locale.clone()
                },
                windows_geo_id: meta.windows_geo_id,
            })
        }
    }

    /// Runs right after Tauri starts up (non-blocking).
    pub async fn initialize(self: &Arc<Self>) {
        let (is_admin, had_stale_snapshot, auto_check_updates, bridge_enabled, bridge_port) = {
            let st = self.state.lock().await;
            (
                st.is_admin,
                st.snapshot.is_some(),
                st.settings.auto_check_updates,
                st.settings.local_bridge_enabled,
                st.settings.local_bridge_port,
            )
        };

        self.add_log(
            LogSeverity::Info,
            "System",
            format!(
                "GeoShield v{} (Tauri v2 Native) started — Admin: {}",
                crate::models::APP_VERSION,
                if is_admin { "Yes" } else { "No (Limited)" }
            ),
        )
        .await;

        if had_stale_snapshot && is_admin {
            self.add_log(
                LogSeverity::Warn,
                "Recovery",
                "Detected leftover snapshot from an unclean shutdown; cleaning stale firewall rules.",
            )
            .await;
            protections::heal_stale_firewall_state(is_admin).await;
        }

        if bridge_enabled {
            let mut st = self.state.lock().await;
            st.bridge.start(bridge_port).await;
        }

        // Capture the user's true original OS timezone before GeoShield ever modifies it
        // (or inherit from an existing snapshot after an unclean restart).
        {
            let snap_tz = {
                self.state
                    .lock()
                    .await
                    .snapshot
                    .as_ref()
                    .and_then(|s| s.original_windows_timezone.clone())
            };
            let orig_tz = match snap_tz {
                Some(t) if !t.trim().is_empty() && !t.eq_ignore_ascii_case("Unknown") => Some(t),
                _ => {
                    let cur = protections::get_current_windows_timezone().await;
                    if !cur.trim().is_empty() && !cur.eq_ignore_ascii_case("Unknown") {
                        Some(cur)
                    } else {
                        None
                    }
                }
            };
            if let Some(tz) = orig_tz {
                let mut st = self.state.lock().await;
                if st.original_os_timezone.is_none() {
                    st.original_os_timezone = Some(tz);
                }
            }
        }

        let protection_enabled = { self.state.lock().await.settings.protection_enabled };
        let _ = self.refresh_all(protection_enabled).await;

        // Non-blocking background leak test & update check
        let coord_leak = Arc::clone(self);
        tokio::spawn(async move {
            let _ = coord_leak.run_leak_test().await;
        });

        if auto_check_updates {
            let coord_upd = Arc::clone(self);
            tokio::spawn(async move {
                let _ = coord_upd.check_updates().await;
            });
        }

        // Start lightweight background VPN monitor (every 4s)
        let coord_watch = Arc::clone(self);
        tokio::spawn(async move {
            coord_watch.vpn_watch_loop().await;
        });
    }

    fn physical_ip_signature(vpn: &VpnStatus) -> String {
        let mut ips: Vec<String> = vpn
            .physical_adapters
            .iter()
            .flat_map(|a| a.ipv4_addresses.iter().cloned())
            .collect();
        ips.sort();
        ips.join(",")
    }

    /// Pure invariant: whenever a VPN tunnel IS connected and Kill Switch is still engaged,
    /// ALWAYS unlock immediately regardless of previous transition state.
    pub fn should_auto_unlock_kill_switch(vpn_connected: bool, kill_switch_engaged: bool) -> bool {
        vpn_connected && kill_switch_engaged
    }

    /// Classifies a periodic GeoIP change so dual-stack IPv4<->IPv6 flips (or same-city VPN pool
    /// IPs) NEVER trigger firewall teardown/rebuild or `ipconfig /flushdns` churn!
    pub fn classify_geo_ip_change(
        prev: Option<&GeoLocationInfo>,
        next: &GeoLocationInfo,
    ) -> GeoResyncScope {
        let Some(prev) = prev else {
            return GeoResyncScope::LocationOnly;
        };
        let same_location = prev.country_code.eq_ignore_ascii_case(&next.country_code)
            && prev.iana_timezone.eq_ignore_ascii_case(&next.iana_timezone)
            && prev.city.eq_ignore_ascii_case(&next.city);
        if same_location {
            GeoResyncScope::None
        } else {
            GeoResyncScope::LocationOnly
        }
    }

    /// Pure helper: checks whether `current_geo` is identical to the pre-VPN residential ISP
    /// baseline so a transient GeoIP timeout during tunnel startup NEVER poisons location sync
    /// with the user's real ISP city/country.
    pub fn is_stale_baseline_geo(
        current_geo: Option<&GeoLocationInfo>,
        baseline_isp_geo: Option<&GeoLocationInfo>,
    ) -> bool {
        match (current_geo, baseline_isp_geo) {
            (Some(cur), Some(base)) => cur.ip == base.ip,
            _ => false,
        }
    }

    async fn get_original_os_timezone(&self) -> Option<String> {
        let existing = {
            let st = self.state.lock().await;
            st.snapshot
                .as_ref()
                .and_then(|s| s.original_windows_timezone.clone())
                .or_else(|| st.original_os_timezone.clone())
        };
        if existing.is_some() {
            return existing;
        }
        let cur = protections::get_current_windows_timezone().await;
        if !cur.trim().is_empty() && !cur.eq_ignore_ascii_case("Unknown") {
            let mut st = self.state.lock().await;
            st.original_os_timezone = Some(cur.clone());
            Some(cur)
        } else {
            None
        }
    }

    async fn reconcile_vpn_with_geo(
        &self,
        mut vpn: VpnStatus,
        geo: Option<&GeoLocationInfo>,
    ) -> VpnStatus {
        if vpn.connected {
            return vpn;
        }
        let orig_tz = self.get_original_os_timezone().await;
        let baseline = { self.state.lock().await.baseline_isp_geo.clone() };
        let local_presence = if geo.is_some() {
            detect_local_vpn_presence().await
        } else {
            false
        };

        let promoted = apply_transparent_vpn_overlay(
            &mut vpn,
            geo,
            baseline.as_ref(),
            orig_tz.as_deref(),
            local_presence,
        );

        // If STILL genuinely non-VPN and the ISP is not a datacenter/VPN org,
        // record/refresh the user's residential ISP baseline for future shift detection.
        if !promoted {
            if let Some(g) = geo {
                if !is_known_vpn_or_datacenter_isp(&g.isp, &g.org) {
                    let mut st = self.state.lock().await;
                    st.baseline_isp_geo = Some(g.clone());
                }
            }
        }
        vpn
    }

    async fn vpn_watch_loop(self: Arc<Self>) {
        let mut ticks: u64 = 0;
        let mut last_phys_sig = String::new();
        loop {
            let ks_active_now = { self.state.lock().await.kill_switch_engaged };
            // Poll faster (1.5s) while Kill Switch is engaged so VPN reconnects unlock immediately!
            let sleep_ms = if ks_active_now { 1500 } else { 4000 };
            tokio::time::sleep(std::time::Duration::from_millis(sleep_ms)).await;
            ticks += 1;

            let (
                enabled,
                auto_mode,
                ks_enabled,
                is_busy,
                poll_secs,
                was_connected,
                prev_ks,
                prev_mode,
                prev_adapter_name,
                prev_adapter_desc,
                pending_geo_resync,
            ) = {
                let st = self.state.lock().await;
                (
                    st.settings.protection_enabled,
                    st.settings.auto_mode,
                    st.settings.kill_switch_enabled,
                    st.is_busy,
                    st.settings.poll_interval_seconds.max(15),
                    st.last_vpn_connected,
                    st.kill_switch_engaged,
                    st.vpn_status.detection_mode.clone(),
                    st.vpn_status.adapter_name.clone(),
                    st.vpn_status.adapter_description.clone(),
                    st.pending_geo_resync,
                )
            };

            if is_busy {
                continue;
            }

            // Use fallible detection so a transient ipconfig/ip timeout on sleep-wake or CPU spike
            // NEVER falsely triggers the Kill Switch!
            let Ok(mut vpn) = try_detect_vpn_status().await else {
                continue;
            };

            // If a Transparent/Upstream VPN (e.g. WireSock NDIS filter or Router/Hotspot VPN)
            // is active and no local TUN/Proxy exists, preserve its connected state across fast
            // 4-second adapter ticks and verify it cleanly on the periodic GeoIP poll below!
            if !vpn.connected && prev_mode == "transparent" {
                vpn.connected = true;
                vpn.detection_mode = "transparent".to_string();
                vpn.adapter_name = prev_adapter_name.clone();
                vpn.adapter_description = prev_adapter_desc.clone();
            }

            let mut now_connected = vpn.connected;

            // 2-step confirmation debounce before declaring a TUN/Proxy VPN drop:
            // prevents false-positive Kill Switch triggers during brief 1s VPN tunnel rekeys!
            if enabled && was_connected && !now_connected && prev_mode != "transparent" {
                tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                match try_detect_vpn_status().await {
                    Ok(confirm_vpn) => {
                        vpn = confirm_vpn;
                        now_connected = vpn.connected;
                    }
                    Err(_) => continue,
                }
            }

            let cur_phys_sig = Self::physical_ip_signature(&vpn);
            {
                let mut st = self.state.lock().await;
                st.vpn_status = vpn.clone();
                st.last_vpn_connected = now_connected;
            }

            // SELF-HEALING INVARIANT: Whenever VPN IS connected while Kill Switch is still engaged
            // (even if `was_connected` was already true due to a concurrent refresh/wake!), ALWAYS
            // immediately unlock Kill Switch so browsers can NEVER stay stuck blocked!
            if Self::should_auto_unlock_kill_switch(now_connected, prev_ks) {
                self.add_log(
                    LogSeverity::Success,
                    "VPN",
                    format!(
                        "VPN active ({}) — unlocking Kill Switch & restoring full access.",
                        vpn.adapter_name.as_deref().unwrap_or("tunnel")
                    ),
                )
                .await;
                let _ = self.unlock_kill_switch().await;
                last_phys_sig = cur_phys_sig;
                if enabled {
                    // Brief settle delay so newly mounted TUN/proxy routes finish binding before GeoIP
                    tokio::time::sleep(std::time::Duration::from_millis(600)).await;
                    let _ = self.refresh_all(true).await;
                } else {
                    self.emit_state().await;
                }
                continue;
            }

            // Confirmed VPN drop while protection active!
            if enabled && ks_enabled && was_connected && !now_connected && !prev_ks {
                self.add_log(
                    LogSeverity::Error,
                    "KillSwitch",
                    "VPN tunnel dropped unexpectedly! Engaging Wi-Fi-safe Kill Switch.",
                )
                .await;
                {
                    let _ops = self.ops_lock.lock().await;
                    let mut snap = self.ensure_snapshot().await;
                    let is_admin = { self.state.lock().await.is_admin };
                    let res = protections::engage_kill_switch(&vpn, is_admin, &mut snap).await;
                    if res.ok {
                        self.save_snapshot_sync(&snap);
                        self.recovery.write_and_arm(&snap, is_admin);
                        let mut st = self.state.lock().await;
                        st.snapshot = Some(snap);
                        st.kill_switch_engaged = true;
                        st.kill_switch_reason = Some("VPN tunnel disconnected".to_string());
                    }
                }
                self.emit_state().await;
                continue;
            } else if enabled && was_connected && !now_connected {
                // Even with Kill Switch OFF, lift physical-NIC DNS & IPv6 rules while VPN is down
                // so the VPN client, Telegram, and OS can always resolve & reconnect cleanly.
                {
                    let _ops = self.ops_lock.lock().await;
                    let (snap_opt, is_admin) = {
                        let st = self.state.lock().await;
                        (st.snapshot.clone(), st.is_admin)
                    };
                    if let Some(mut snap) = snap_opt {
                        if is_admin {
                            protections::restore_browser_doh_policies(&snap);
                            protections::remove_firewall_rules_matching(&mut snap, |r| {
                                r.starts_with("GeoShield_DNS_")
                                    || r == "GeoShield_IPv6_Block_Outbound"
                            })
                            .await;
                            self.save_snapshot_sync(&snap);
                            let mut st = self.state.lock().await;
                            st.snapshot = Some(snap);
                        }
                    }
                }
                self.emit_state().await;
                continue;
            }

            // VPN transitioned from disconnected -> connected (TUN or System Proxy)!
            if !was_connected && now_connected {
                self.add_log(
                    LogSeverity::Success,
                    "VPN",
                    format!(
                        "VPN connected ({}) — syncing location & refreshing shields.",
                        vpn.adapter_name.as_deref().unwrap_or("tunnel")
                    ),
                )
                .await;
                last_phys_sig = cur_phys_sig;
                if enabled {
                    // Let fresh Wintun/sing-tun routes & tunnel DNS settle before first GeoIP probe
                    tokio::time::sleep(std::time::Duration::from_millis(600)).await;
                    let _ = self.refresh_all(true).await;
                } else {
                    self.emit_state().await;
                }
                continue;
            }

            // Detect Wi-Fi/Ethernet DHCP IP renewal after long sessions or sleep/wake:
            // re-apply firewall rules cleanly so stale-IP rules never linger!
            if enabled
                && now_connected
                && !last_phys_sig.is_empty()
                && !cur_phys_sig.is_empty()
                && cur_phys_sig != last_phys_sig
            {
                last_phys_sig = cur_phys_sig;
                self.add_log(
                    LogSeverity::Info,
                    "Network",
                    "Physical network IP changed (DHCP renewal / wake) — refreshing firewall rules.",
                )
                .await;
                let _ = self.apply_all_active_protections().await;
                continue;
            }
            if !cur_phys_sig.is_empty() {
                last_phys_sig = cur_phys_sig;
            }

            // Periodic GeoIP check (every ~16s — or immediately on the next tick when a fresh VPN
            // tunnel's initial GeoIP timed out!). Also runs while waiting for a VPN so Transparent
            // (WireSock NDIS/WFP) and Upstream (Router/Hotspot) VPNs auto-detect seamlessly!
            let effective_poll = poll_secs.min(16);
            let tick_seconds = if ks_active_now { ticks * 2 } else { ticks * 4 };
            let should_poll_geo = pending_geo_resync || tick_seconds >= effective_poll;
            if should_poll_geo {
                ticks = 0;
                if enabled && auto_mode {
                    if let Some(geo) = fetch_current_geo_ip().await {
                        {
                            let mut st = self.state.lock().await;
                            st.pending_geo_resync = false;
                        }

                        if vpn.detection_mode == "tunnel" || vpn.detection_mode == "proxy" {
                            let (ip_changed, scope, missing_target) = {
                                let st = self.state.lock().await;
                                let changed = st.last_vpn_ip.as_deref() != Some(geo.ip.as_str());
                                let sc = Self::classify_geo_ip_change(st.geo_ip.as_ref(), &geo);
                                (changed, sc, st.active_target.is_none())
                            };
                            if missing_target || ip_changed {
                                match if missing_target {
                                    GeoResyncScope::LocationOnly
                                } else {
                                    scope
                                } {
                                    GeoResyncScope::None => {
                                        // Dual-stack IPv4<->IPv6 or same-city VPN pool flip:
                                        // update displayed IP quietly with ZERO firewall / DNS churn!
                                        let mut st = self.state.lock().await;
                                        st.last_vpn_ip = Some(geo.ip.clone());
                                        st.geo_ip = Some(geo);
                                        drop(st);
                                        self.emit_state().await;
                                    }
                                    GeoResyncScope::LocationOnly => {
                                        self.add_log(
                                            LogSeverity::Info,
                                            "GeoIP",
                                            format!(
                                                "VPN location synced to {} ({}, {} | {}). Updating timezone & location.",
                                                geo.ip, geo.city, geo.country_code, geo.iana_timezone
                                            ),
                                        )
                                        .await;
                                        {
                                            let mut st = self.state.lock().await;
                                            st.last_vpn_ip = Some(geo.ip.clone());
                                            st.geo_ip = Some(geo);
                                            st.leak_report.stun_result = None;
                                        }
                                        // Lightweight location-only sync: updates TZ/GeoID/Locale/Bridge
                                        // WITHOUT tearing down firewall rules or flushing DNS!
                                        let _ = self.sync_location_and_timezone_only().await;
                                        let _ = self.run_leak_test().await;
                                    }
                                }
                            }
                        } else {
                            // No local TUN and no OS System Proxy: evaluate Layer-3 Transparent / Upstream VPN!
                            let mut fresh_base = vpn.clone();
                            fresh_base.connected = false;
                            fresh_base.detection_mode = "none".to_string();
                            fresh_base.adapter_name = None;
                            fresh_base.adapter_description = None;

                            let evaluated = self.reconcile_vpn_with_geo(fresh_base, Some(&geo)).await;
                            let was_transparent = vpn.detection_mode == "transparent";

                            if evaluated.connected && !was_transparent {
                                // Transparent / Upstream VPN just came online!
                                self.add_log(
                                    LogSeverity::Success,
                                    "VPN",
                                    format!(
                                        "VPN connected ({}) — {} ({}, {} | {}). Syncing shields.",
                                        evaluated.adapter_name.as_deref().unwrap_or("Transparent VPN"),
                                        geo.ip,
                                        geo.city,
                                        geo.country_code,
                                        geo.iana_timezone
                                    ),
                                )
                                .await;
                                {
                                    let mut st = self.state.lock().await;
                                    st.vpn_status = evaluated.clone();
                                    st.last_vpn_connected = true;
                                    st.last_vpn_ip = Some(geo.ip.clone());
                                    st.geo_ip = Some(geo);
                                    st.leak_report.stun_result = None;
                                }
                                if prev_ks {
                                    let _ = self.unlock_kill_switch().await;
                                }
                                let _ = self.apply_all_active_protections().await;
                                let _ = self.run_leak_test().await;
                            } else if !evaluated.connected && was_transparent {
                                // Transparent / Upstream VPN dropped back to real residential ISP!
                                {
                                    let mut st = self.state.lock().await;
                                    st.vpn_status = evaluated.clone();
                                    st.last_vpn_connected = false;
                                    st.last_vpn_ip = Some(geo.ip.clone());
                                    st.geo_ip = Some(geo);
                                    st.waiting_for_vpn = true;
                                    st.active_target = None;
                                }
                                if ks_enabled && !prev_ks {
                                    self.add_log(
                                        LogSeverity::Error,
                                        "KillSwitch",
                                        "Transparent/Upstream VPN dropped (real ISP IP detected)! Engaging Kill Switch.",
                                    )
                                    .await;
                                    let _ops = self.ops_lock.lock().await;
                                    let mut snap = self.ensure_snapshot().await;
                                    let is_admin = { self.state.lock().await.is_admin };
                                    let res = protections::engage_kill_switch(
                                        &evaluated,
                                        is_admin,
                                        &mut snap,
                                    )
                                    .await;
                                    if res.ok {
                                        self.save_snapshot_sync(&snap);
                                        self.recovery.write_and_arm(&snap, is_admin);
                                        let mut st = self.state.lock().await;
                                        st.snapshot = Some(snap);
                                        st.kill_switch_engaged = true;
                                        st.kill_switch_reason = Some(
                                            "Transparent/Upstream VPN disconnected".to_string(),
                                        );
                                    }
                                } else {
                                    self.add_log(
                                        LogSeverity::Warn,
                                        "VPN",
                                        "Transparent/Upstream VPN disconnected — waiting for VPN.",
                                    )
                                    .await;
                                }
                                self.sync_bridge_payload().await;
                                self.refresh_fast_leak_vectors().await;
                                self.emit_state().await;
                            } else if evaluated.connected && was_transparent {
                                // Still on transparent/upstream VPN: check if exit server/city changed
                                let (ip_changed, scope) = {
                                    let st = self.state.lock().await;
                                    let changed =
                                        st.last_vpn_ip.as_deref() != Some(geo.ip.as_str());
                                    let sc = Self::classify_geo_ip_change(st.geo_ip.as_ref(), &geo);
                                    (changed, sc)
                                };
                                if ip_changed {
                                    let mut st = self.state.lock().await;
                                    st.vpn_status = evaluated;
                                    st.last_vpn_ip = Some(geo.ip.clone());
                                    st.geo_ip = Some(geo.clone());
                                    if scope == GeoResyncScope::LocationOnly {
                                        st.leak_report.stun_result = None;
                                    }
                                    drop(st);
                                    if scope == GeoResyncScope::LocationOnly {
                                        self.add_log(
                                            LogSeverity::Info,
                                            "GeoIP",
                                            format!(
                                                "VPN location changed to {} ({}, {}). Syncing timezone & location.",
                                                geo.ip, geo.city, geo.country_code
                                            ),
                                        )
                                        .await;
                                        let _ = self.sync_location_and_timezone_only().await;
                                        let _ = self.run_leak_test().await;
                                    } else {
                                        self.emit_state().await;
                                    }
                                }
                            } else {
                                // Still genuinely non-VPN: quietly keep displayed GeoIP fresh
                                let mut st = self.state.lock().await;
                                st.last_vpn_ip = Some(geo.ip.clone());
                                st.geo_ip = Some(geo);
                            }
                        }
                    }
                }
            }
        }
    }

    pub async fn refresh_all(&self, apply_protections: bool) -> ActionResult {
        {
            let mut st = self.state.lock().await;
            st.is_busy = true;
        }
        self.emit_state().await;

        let (raw_vpn, geo) = tokio::join!(detect_vpn_status(), fetch_current_geo_ip());
        let vpn = self.reconcile_vpn_with_geo(raw_vpn, geo.as_ref()).await;

        let mut skipped_stale_geo = false;
        {
            let mut st = self.state.lock().await;
            st.vpn_status = vpn.clone();
            st.last_vpn_connected = vpn.connected;
            if let Some(ref g) = geo {
                let ip_changed = st.last_vpn_ip.as_deref() != Some(g.ip.as_str());
                st.last_vpn_ip = Some(g.ip.clone());
                st.geo_ip = Some(g.clone());
                st.pending_geo_resync = false;
                if ip_changed {
                    st.leak_report.stun_result = None;
                }
            } else if vpn.connected && st.settings.auto_mode {
                // GeoIP timed out while VPN is active (e.g. fresh TUN route still warming up).
                // NEVER poison active_target with the stale pre-VPN residential ISP GeoIP!
                st.pending_geo_resync = true;
                if Self::is_stale_baseline_geo(st.geo_ip.as_ref(), st.baseline_isp_geo.as_ref()) {
                    st.geo_ip = None;
                    skipped_stale_geo = true;
                }
            }
            st.active_target = Self::resolve_target(&st.settings, st.geo_ip.as_ref());
            st.waiting_for_vpn = st.settings.protection_enabled && st.settings.auto_mode && !vpn.connected;
        }

        if vpn.connected {
            self.add_log(
                LogSeverity::Info,
                "VPN",
                format!(
                    "Detected VPN [{}] \"{}\" ({}) | IPv4={} | {} total adapter(s).",
                    vpn.detection_mode,
                    vpn.adapter_name.as_deref().unwrap_or("unknown"),
                    vpn.adapter_description.as_deref().unwrap_or("—"),
                    vpn.vpn_ipv4.as_deref().unwrap_or("none"),
                    vpn.all_adapters.len()
                ),
            )
            .await;
        } else {
            let names: Vec<String> = vpn
                .all_adapters
                .iter()
                .map(|a| format!("{} ({})", a.name, a.description))
                .collect();
            let proxy = detect_system_proxy_summary();
            self.add_log(
                LogSeverity::Warn,
                "VPN",
                format!(
                    "No VPN tunnel matched across {} adapter(s): [{}] | SystemProxy: {}",
                    vpn.all_adapters.len(),
                    if names.is_empty() {
                        "none".to_string()
                    } else {
                        names.join("; ")
                    },
                    proxy
                ),
            )
            .await;
        }

        if let Some(ref g) = geo {
            self.add_log(
                LogSeverity::Info,
                "GeoIP",
                format!(
                    "Detected IP {} ({}, {} | {}) via {}.",
                    g.ip, g.city, g.country_code, g.iana_timezone, g.provider
                ),
            )
            .await;
        } else if skipped_stale_geo {
            self.add_log(
                LogSeverity::Warn,
                "GeoIP",
                "GeoIP lookup timed out while VPN tunnel warmed up — skipped stale pre-VPN IP and retrying automatically.",
            )
            .await;
        }

        self.sync_bridge_payload().await;

        let mut result = ActionResult::ok("Refreshed VPN & GeoIP status.");
        if apply_protections {
            let enabled = { self.state.lock().await.settings.protection_enabled };
            if enabled {
                result = self.apply_all_active_protections().await;
            }
        }

        // Always run a live leak audit (including fresh STUN probe) on Re-check so no stale STUN IP ever persists
        let _ = self.run_leak_test().await;

        {
            let mut st = self.state.lock().await;
            st.is_busy = false;
        }
        self.emit_state().await;
        result
    }

    /// Lightweight location/timezone/locale/bridge sync used when the VPN exit switches
    /// countries/cities while the VPN tunnel & physical network adapters stayed intact.
    /// Deliberately avoids tearing down firewall rules, rewriting unchanged browser policies,
    /// or calling `ipconfig /flushdns` so active browser tabs & streams never hiccup!
    pub async fn sync_location_and_timezone_only(&self) -> ActionResult {
        let _ops = self.ops_lock.lock().await;
        let (settings, geo_ip, is_admin) = {
            let st = self.state.lock().await;
            (st.settings.clone(), st.geo_ip.clone(), st.is_admin)
        };
        if !settings.protection_enabled {
            return ActionResult::ok("Protection is OFF.");
        }
        let target = Self::resolve_target(&settings, geo_ip.as_ref());
        {
            let mut st = self.state.lock().await;
            st.active_target = target.clone();
        }
        let mut snap = self.ensure_snapshot().await;
        if let Some(ref t) = target {
            if settings.location_spoofing_enabled {
                let _ = protections::enable_location_spoof(t, is_admin, &mut snap);
            }
            let _ = protections::apply_region_and_locale(t, settings.locale_sync_enabled, &mut snap);
            if settings.timezone_spoofing_enabled {
                let utc_hint = geo_ip
                    .as_ref()
                    .map(|g| g.utc_offset.clone())
                    .filter(|s| !s.trim().is_empty());
                #[cfg(windows)]
                let target_os_tz = &t.windows_timezone;
                #[cfg(not(windows))]
                let target_os_tz = &t.iana_timezone;
                let (r, applied) = protections::apply_timezone(
                    target_os_tz,
                    utc_hint.as_deref(),
                    is_admin,
                    &mut snap,
                )
                .await;
                if r.ok {
                    self.add_log(LogSeverity::Success, "Timezone", r.message).await;
                } else {
                    self.add_log(LogSeverity::Error, "Timezone", r.message).await;
                }
                if let Some(applied_tz) = applied {
                    let mut st = self.state.lock().await;
                    if let Some(ref mut active) = st.active_target {
                        #[cfg(windows)]
                        {
                            active.windows_timezone = applied_tz;
                        }
                        #[cfg(not(windows))]
                        {
                            active.iana_timezone = applied_tz;
                        }
                    }
                }
            }
        }
        self.save_snapshot_sync(&snap);
        {
            let mut st = self.state.lock().await;
            st.snapshot = Some(snap);
        }
        self.sync_bridge_payload().await;
        self.refresh_fast_leak_vectors().await;
        self.emit_state().await;
        ActionResult::ok("Location & timezone synced cleanly.")
    }

    pub async fn apply_all_active_protections(&self) -> ActionResult {
        let _ops = self.ops_lock.lock().await;
        let (settings, vpn_status, geo_ip, is_admin, prev_ks) = {
            let st = self.state.lock().await;
            (
                st.settings.clone(),
                st.vpn_status.clone(),
                st.geo_ip.clone(),
                st.is_admin,
                st.kill_switch_engaged,
            )
        };

        if !settings.protection_enabled {
            return ActionResult::ok("Protection is OFF.");
        }

        // If Auto Mode & no VPN yet, wait safely without spoofing ISP IP
        if settings.auto_mode && !vpn_status.connected {
            {
                let mut st = self.state.lock().await;
                st.waiting_for_vpn = true;
                st.active_target = None;
            }
            self.sync_bridge_payload().await;
            self.emit_state().await;
            self.add_log(
                LogSeverity::Warn,
                "Shield",
                "Auto Mode armed — waiting for a VPN tunnel before syncing timezone/location.",
            )
            .await;
            return ActionResult::ok("Armed — waiting for VPN connection.");
        }

        let target = Self::resolve_target(&settings, geo_ip.as_ref());
        {
            let mut st = self.state.lock().await;
            st.waiting_for_vpn = false;
            st.active_target = target.clone();
        }

        let mut snap = self.ensure_snapshot().await;
        // Self-healing: if VPN is connected while Kill Switch state or KS rules are still present,
        // disengage & purge all GeoShield_KS_* rules immediately before re-applying protections!
        if vpn_status.connected
            && (prev_ks
                || snap
                    .created_firewall_rules
                    .iter()
                    .any(|r| r.starts_with("GeoShield_KS_")))
        {
            protections::disengage_kill_switch(&mut snap, is_admin).await;
            let mut st = self.state.lock().await;
            st.kill_switch_engaged = false;
            st.kill_switch_reason = None;
        }
        let mut needs_admin = false;

        // 1. Synchronous native Win32 Registry protections (< 2 ms total!)
        if let Some(ref t) = target {
            if settings.location_spoofing_enabled {
                let _ = protections::enable_location_spoof(t, is_admin, &mut snap);
            }
            let _ = protections::apply_region_and_locale(t, settings.locale_sync_enabled, &mut snap);
        }

        // 2. Run Timezone + WebRTC + DNS/IPv6 protections cleanly
        let mut tz_snap = snap.clone();
        let mut webrtc_snap = snap.clone();
        let mut dns_snap = snap.clone();

        let utc_offset_hint = geo_ip
            .as_ref()
            .map(|g| g.utc_offset.clone())
            .filter(|s| !s.trim().is_empty());

        let tz_fut = async {
            if settings.timezone_spoofing_enabled {
                if let Some(ref t) = target {
                    #[cfg(windows)]
                    let target_os_tz = &t.windows_timezone;
                    #[cfg(not(windows))]
                    let target_os_tz = &t.iana_timezone;
                    return Some(
                        protections::apply_timezone(
                            target_os_tz,
                            utc_offset_hint.as_deref(),
                            is_admin,
                            &mut tz_snap,
                        )
                        .await,
                    );
                }
            }
            None
        };

        let webrtc_fut = async {
            if settings.webrtc_protection_enabled {
                Some(
                    protections::enable_webrtc_protection(
                        settings.webrtc_strict_mode,
                        &vpn_status,
                        is_admin,
                        &mut webrtc_snap,
                    )
                    .await,
                )
            } else {
                protections::disable_and_restore_webrtc(&mut webrtc_snap, is_admin).await;
                None
            }
        };

        let dns_fut = async {
            if settings.dns_ip_protection_enabled {
                Some(
                    protections::enable_dns_ip_protection(
                        settings.block_ipv6_leak,
                        &vpn_status,
                        is_admin,
                        &mut dns_snap,
                    )
                    .await,
                )
            } else {
                protections::disable_and_restore_dns_ip(&mut dns_snap, is_admin).await;
                None
            }
        };

        let (tz_res, webrtc_res, dns_res) = tokio::join!(tz_fut, webrtc_fut, dns_fut);

        // Merge snapshot backups & created firewall rules
        if snap.original_windows_timezone.is_none() {
            snap.original_windows_timezone = tz_snap.original_windows_timezone;
        }
        for s in [&webrtc_snap, &dns_snap] {
            for b in &s.registry_backups {
                snap.add_registry_backup_once(b.clone());
            }
        }
        // Rebuild rule list from the authoritative disjoint prefixes
        let ks_rules: Vec<String> = snap
            .created_firewall_rules
            .iter()
            .filter(|r| r.starts_with("GeoShield_KS_"))
            .cloned()
            .collect();
        snap.created_firewall_rules = ks_rules;
        for r in webrtc_snap
            .created_firewall_rules
            .iter()
            .filter(|r| r.starts_with("GeoShield_WebRTC_"))
        {
            snap.add_firewall_rule_name(r);
        }
        for r in dns_snap
            .created_firewall_rules
            .iter()
            .filter(|r| r.starts_with("GeoShield_DNS_") || r.as_str() == "GeoShield_IPv6_Block_Outbound")
        {
            snap.add_firewall_rule_name(r);
        }

        let mut tz_error: Option<String> = None;
        let mut applied_win_tz: Option<String> = None;
        if let Some((ref r, ref applied)) = tz_res {
            if let Some(a) = applied {
                applied_win_tz = Some(a.clone());
            }
            if r.requires_admin == Some(true) {
                needs_admin = true;
            } else if !r.ok {
                tz_error = Some(r.message.clone());
                self.add_log(LogSeverity::Error, "Timezone", r.message.clone()).await;
            } else {
                self.add_log(LogSeverity::Success, "Timezone", r.message.clone()).await;
            }
        }
        for (cat, res_opt) in [("WebRTC", webrtc_res), ("DNS/IP", dns_res)] {
            if let Some(r) = res_opt {
                if r.requires_admin == Some(true) {
                    needs_admin = true;
                } else if !r.ok {
                    self.add_log(LogSeverity::Error, cat, r.message.clone()).await;
                }
            }
        }

        self.save_snapshot_sync(&snap);
        self.recovery.write_and_arm(&snap, is_admin);

        {
            let mut st = self.state.lock().await;
            st.snapshot = Some(snap);
            // Clear stale STUN probe whenever protections / firewall rules were just updated
            st.leak_report.stun_result = None;
            if let (Some(ref applied), Some(ref mut active)) = (&applied_win_tz, &mut st.active_target) {
                #[cfg(windows)]
                {
                    active.windows_timezone = applied.clone();
                }
                #[cfg(not(windows))]
                {
                    active.iana_timezone = applied.clone();
                }
            }
        }

        self.sync_bridge_payload().await;
        self.refresh_fast_leak_vectors().await;
        self.emit_state().await;

        if needs_admin {
            self.add_log(
                LogSeverity::Warn,
                "Shield",
                "Some OS protections need Administrator rights. Click 'Run as Admin' for full protection.",
            )
            .await;
            ActionResult::needs_admin("Partial protection active — Run as Admin for Firewall & Timezone.")
        } else if let Some(err_msg) = tz_error {
            ActionResult::err(err_msg)
        } else if target.is_none() && settings.auto_mode {
            self.add_log(
                LogSeverity::Warn,
                "GeoIP",
                "VPN active — network shields applied; waiting for fresh GeoIP to sync timezone & location.",
            )
            .await;
            ActionResult::ok("Protected (Syncing GeoIP...)")
        } else {
            let loc_label = target
                .as_ref()
                .map(|t| format!("{}, {}", t.city, t.country_code))
                .unwrap_or_else(|| "VPN".to_string());
            self.add_log(
                LogSeverity::Success,
                "Shield",
                format!("All active protections synced to {}.", loc_label),
            )
            .await;
            ActionResult::ok(format!("Protected ({})", loc_label))
        }
    }

    pub async fn set_protection(&self, enabled: bool) -> ActionResult {
        {
            let mut st = self.state.lock().await;
            st.settings.protection_enabled = enabled;
            st.is_busy = true;
            self.save_settings_sync(&st.settings);
        }
        self.emit_state().await;

        let res = if enabled {
            self.add_log(LogSeverity::Info, "Shield", "Enabling GeoShield protection...").await;
            let (raw_vpn, geo) = tokio::join!(detect_vpn_status(), fetch_current_geo_ip());
            let vpn = self.reconcile_vpn_with_geo(raw_vpn, geo.as_ref()).await;
            let mut skipped_stale_geo = false;
            {
                let mut st = self.state.lock().await;
                st.vpn_status = vpn.clone();
                st.last_vpn_connected = st.vpn_status.connected;
                if let Some(ref g) = geo {
                    st.last_vpn_ip = Some(g.ip.clone());
                    st.geo_ip = Some(g.clone());
                    st.pending_geo_resync = false;
                } else if vpn.connected && st.settings.auto_mode {
                    st.pending_geo_resync = true;
                    if Self::is_stale_baseline_geo(
                        st.geo_ip.as_ref(),
                        st.baseline_isp_geo.as_ref(),
                    ) {
                        st.geo_ip = None;
                        skipped_stale_geo = true;
                    }
                }
            }
            if vpn.connected {
                self.add_log(
                    LogSeverity::Info,
                    "VPN",
                    format!(
                        "Detected VPN [{}] \"{}\" ({}).",
                        vpn.detection_mode,
                        vpn.adapter_name.as_deref().unwrap_or("unknown"),
                        vpn.adapter_description.as_deref().unwrap_or("—"),
                    ),
                )
                .await;
            }
            if let Some(ref g) = geo {
                self.add_log(
                    LogSeverity::Info,
                    "GeoIP",
                    format!(
                        "Detected IP {} ({}, {} | {}) via {}.",
                        g.ip, g.city, g.country_code, g.iana_timezone, g.provider
                    ),
                )
                .await;
            } else if skipped_stale_geo {
                self.add_log(
                    LogSeverity::Warn,
                    "GeoIP",
                    "GeoIP lookup timed out while VPN tunnel warmed up — skipped stale pre-VPN IP and retrying automatically.",
                )
                .await;
            }
            self.apply_all_active_protections().await
        } else {
            self.add_log(LogSeverity::Info, "Shield", "Disabling protection & restoring system defaults...").await;
            self.restore_all_original_settings().await
        };

        {
            let mut st = self.state.lock().await;
            st.is_busy = false;
        }
        self.sync_bridge_payload().await;
        self.emit_state().await;
        res
    }

    pub async fn restore_all_original_settings(&self) -> ActionResult {
        let _ops = self.ops_lock.lock().await;
        let (snap_opt, is_admin, had_ks) = {
            let mut st = self.state.lock().await;
            let ks_was_on = st.kill_switch_engaged;
            st.waiting_for_vpn = false;
            st.kill_switch_engaged = false;
            st.kill_switch_reason = None;
            st.active_target = None;
            (st.snapshot.clone(), st.is_admin, ks_was_on)
        };

        if let Some(mut snap) = snap_opt {
            // Restore native Registry entries instantly (< 1 ms)
            protections::restore_location_spoof(&snap, is_admin);

            // Restore Timezone, WebRTC, DNS/IPv6 (and Kill Switch only if active/present) concurrently
            let mut webrtc_snap = snap.clone();
            let mut dns_snap = snap.clone();
            let mut ks_snap = snap.clone();
            let needs_ks_cleanup = had_ks
                || snap
                    .created_firewall_rules
                    .iter()
                    .any(|r| r.starts_with("GeoShield_KS_"));

            tokio::join!(
                protections::restore_timezone_and_locale(&snap, is_admin),
                protections::disable_and_restore_webrtc(&mut webrtc_snap, is_admin),
                protections::disable_and_restore_dns_ip(&mut dns_snap, is_admin),
                async {
                    if needs_ks_cleanup {
                        protections::disengage_kill_switch(&mut ks_snap, is_admin).await;
                    }
                },
            );

            snap.created_firewall_rules.clear();
            self.clear_snapshot_sync();
            self.recovery.disarm(is_admin);

            {
                let mut st = self.state.lock().await;
                st.snapshot = None;
            }
            self.add_log(
                LogSeverity::Success,
                "Restore",
                "Restored original Windows timezone, locale, DNS, browser policies & firewall rules.",
            )
            .await;
        } else {
            self.recovery.disarm(is_admin);
        }

        self.sync_bridge_payload().await;
        self.refresh_fast_leak_vectors().await;
        self.emit_state().await;
        ActionResult::ok("System defaults restored.")
    }

    /// Stops the local bridge (freeing port 47821) prior to Unix elevation handoff.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub async fn pause_for_relaunch(&self) {
        let mut st = self.state.lock().await;
        st.bridge.stop();
        st.is_restoring_on_exit = true;
    }

    /// Resumes the local bridge if the user cancels or fails Unix elevation.
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    pub async fn resume_after_cancelled_relaunch(&self) {
        let (enabled, port) = {
            let mut st = self.state.lock().await;
            st.is_restoring_on_exit = false;
            (st.settings.local_bridge_enabled, st.settings.local_bridge_port)
        };
        if enabled {
            let mut st = self.state.lock().await;
            if !st.bridge.is_running() {
                st.bridge.start(port).await;
            }
        }
        self.emit_state().await;
    }

    /// Synchronous shutdown/exit cleanup (called on Quit or Windows Shutdown).
    pub fn restore_sync_for_shutdown(&self) {
        if let Ok(mut st) = self.state.try_lock() {
            if st.is_restoring_on_exit {
                return;
            }
            st.is_restoring_on_exit = true;
            st.bridge.stop();
            if st.settings.restore_on_exit || st.kill_switch_engaged {
                let is_admin = st.is_admin;
                let snap = st.snapshot.clone();
                self.recovery.restore_sync_now(snap.as_ref(), is_admin);
                st.snapshot = None;
                st.kill_switch_engaged = false;
            }
        } else {
            // Fallback if lock held during abrupt shutdown
            let is_admin = is_administrator();
            let snap = load_snapshot_file(&self.snapshot_path);
            self.recovery.restore_sync_now(snap.as_ref(), is_admin);
        }
    }

    /// Fast local leak-vector refresh (~20 ms, no STUN network wait) so the Zone, DNS,
    /// WebRTC policy, IPv6, and VPN shields update immediately after any toggle or profile switch.
    pub async fn refresh_fast_leak_vectors(&self) {
        let (geo_ip, vpn_status, active_target, settings, prev_stun) = {
            let st = self.state.lock().await;
            (
                st.geo_ip.clone(),
                st.vpn_status.clone(),
                st.active_target.clone(),
                st.settings.clone(),
                st.leak_report.stun_result.clone(),
            )
        };

        let sys_tz = protections::get_current_windows_timezone().await;
        let report = Self::build_leak_report(
            geo_ip.as_ref(),
            &vpn_status,
            active_target.as_ref(),
            &settings,
            prev_stun,
            sys_tz,
        );

        let mut st = self.state.lock().await;
        st.leak_report = report;
    }

    pub async fn run_leak_test(&self) -> ActionResult {
        let (geo_ip, vpn_status, active_target, settings) = {
            let st = self.state.lock().await;
            (
                st.geo_ip.clone(),
                st.vpn_status.clone(),
                st.active_target.clone(),
                st.settings.clone(),
            )
        };

        let (stun_res, sys_tz) = tokio::join!(
            probe_stun_servers(1500),
            protections::get_current_windows_timezone()
        );
        let report = Self::build_leak_report(
            geo_ip.as_ref(),
            &vpn_status,
            active_target.as_ref(),
            &settings,
            Some(stun_res),
            sys_tz,
        );

        {
            let mut st = self.state.lock().await;
            st.leak_report = report;
        }
        self.emit_state().await;
        ActionResult::ok("Leak audit complete.")
    }

    fn build_leak_report(
        geo_ip: Option<&GeoLocationInfo>,
        vpn_status: &VpnStatus,
        active_target: Option<&ActiveLocationTarget>,
        settings: &AppSettings,
        stun_opt: Option<crate::models::StunProbeResult>,
        sys_tz: String,
    ) -> LeakReport {
        let webrtc_policy = protections::is_webrtc_policy_active();
        let smhnr_disabled = protections::is_smart_multihomed_disabled();
        let doh_active = protections::is_ecs_free_doh_policy_active();

        // 1. VPN
        let vpn = if vpn_status.connected {
            LeakVectorStatus {
                status: ProtectionLevel::Protected,
                title: "VPN Tunnel".into(),
                summary: format!(
                    "Connected ({})",
                    vpn_status.adapter_name.as_deref().unwrap_or("VPN")
                ),
                details: format!(
                    "Active VPN interface {} ({}).",
                    vpn_status
                        .adapter_description
                        .as_deref()
                        .or(vpn_status.adapter_name.as_deref())
                        .unwrap_or("VPN"),
                    vpn_status
                        .vpn_ipv4
                        .as_deref()
                        .or(vpn_status.vpn_ipv6.as_deref())
                        .unwrap_or("active")
                ),
            }
        } else {
            LeakVectorStatus {
                status: ProtectionLevel::Warning,
                title: "VPN Tunnel".into(),
                summary: "No VPN detected".into(),
                details: "No active VPN tunnel interface detected. Real ISP public IP may be exposed.".into(),
            }
        };

        // 2. WebRTC / STUN
        let webrtc = match &stun_opt {
            Some(stun_res) if !stun_res.success => LeakVectorStatus {
                status: ProtectionLevel::Protected,
                title: "WebRTC / STUN".into(),
                summary: "STUN UDP blocked".into(),
                details: format!(
                    "Outbound UDP STUN timed out ({}).{}",
                    stun_res.server,
                    if webrtc_policy {
                        " Browser WebRTC policies active."
                    } else {
                        ""
                    }
                ),
            },
            Some(stun_res) => {
                if let (Some(g), Some(ref rip)) = (geo_ip, &stun_res.reflexive_ip) {
                    if rip != &g.ip {
                        LeakVectorStatus {
                            status: ProtectionLevel::Leak,
                            title: "WebRTC / STUN".into(),
                            summary: format!("LEAK: {}", rip),
                            details: format!(
                                "STUN reflexive IP ({}) differs from HTTP public IP ({})!",
                                rip, g.ip
                            ),
                        }
                    } else if webrtc_policy || settings.webrtc_protection_enabled {
                        LeakVectorStatus {
                            status: ProtectionLevel::Protected,
                            title: "WebRTC / STUN".into(),
                            summary: format!("Protected ({})", rip),
                            details: format!(
                                "STUN IP matches public IP ({}) and WebRTC policies are active.",
                                rip
                            ),
                        }
                    } else {
                        LeakVectorStatus {
                            status: ProtectionLevel::Warning,
                            title: "WebRTC / STUN".into(),
                            summary: "Unprotected".into(),
                            details: format!(
                                "STUN matches {}, but WebRTC policies & STUN firewall are OFF.",
                                rip
                            ),
                        }
                    }
                } else {
                    LeakVectorStatus {
                        status: ProtectionLevel::Protected,
                        title: "WebRTC / STUN".into(),
                        summary: "Protected".into(),
                        details: "STUN probe completed cleanly.".into(),
                    }
                }
            }
            None => {
                if webrtc_policy && settings.webrtc_protection_enabled {
                    LeakVectorStatus {
                        status: ProtectionLevel::Protected,
                        title: "WebRTC / STUN".into(),
                        summary: "Policies active".into(),
                        details: "Browser WebRTC policies & STUN firewall rules are active.".into(),
                    }
                } else {
                    LeakVectorStatus {
                        status: ProtectionLevel::Unknown,
                        title: "WebRTC / STUN".into(),
                        summary: "Checking...".into(),
                        details: "Waiting for STUN probe result.".into(),
                    }
                }
            }
        };

        // 3. DNS
        let phys_dns: Vec<String> = vpn_status
            .physical_adapters
            .iter()
            .flat_map(|a| a.dns_servers.clone())
            .collect();
        let dns = if !vpn_status.connected {
            LeakVectorStatus {
                status: ProtectionLevel::Warning,
                title: "DNS Routing".into(),
                summary: "Using ISP/Local DNS".into(),
                details: format!(
                    "No VPN detected. Active physical DNS: {}.",
                    if phys_dns.is_empty() {
                        "Auto".into()
                    } else {
                        phys_dns.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
                    }
                ),
            }
        } else if settings.dns_ip_protection_enabled && (smhnr_disabled || doh_active) {
            LeakVectorStatus {
                status: ProtectionLevel::Protected,
                title: "DNS Routing".into(),
                summary: if doh_active {
                    "Encrypted DoH (Zero ECS)".into()
                } else {
                    "Forced via VPN".into()
                },
                details: format!(
                    "{}VPN DNS: {}.",
                    if doh_active {
                        "Browser DoH set to ECS-free Cloudflare (1.1.1.1 / 1.0.0.1, automatic fallback) & Smart Multi-Homed disabled. Reload chrome://policy or restart open browsers if just updated. "
                    } else {
                        "Smart Multi-Homed disabled & browser physical port 53 blocked. "
                    },
                    if vpn_status.vpn_dns_servers.is_empty() {
                        "Tunnel default".into()
                    } else {
                        vpn_status.vpn_dns_servers.join(", ")
                    }
                ),
            }
        } else if !smhnr_disabled && !phys_dns.is_empty() {
            LeakVectorStatus {
                status: ProtectionLevel::Leak,
                title: "DNS Routing".into(),
                summary: "Potential DNS leak".into(),
                details: "Smart Multi-Homed DNS is enabled while physical adapters hold DNS servers.".into(),
            }
        } else {
            LeakVectorStatus {
                status: ProtectionLevel::Protected,
                title: "DNS Routing".into(),
                summary: "VPN DNS active".into(),
                details: "DNS queries routed via VPN tunnel.".into(),
            }
        };

        // 4. IPv6
        let ipv6 = if let Some(ref v6) = geo_ip.and_then(|g| g.ipv6.clone()) {
            if vpn_status.connected && vpn_status.vpn_ipv6.is_none() {
                LeakVectorStatus {
                    status: ProtectionLevel::Leak,
                    title: "IPv6 Leak".into(),
                    summary: format!("LEAK: {}", v6),
                    details: format!("Public IPv6 ({}) reachable outside IPv4-only VPN!", v6),
                }
            } else {
                LeakVectorStatus {
                    status: if vpn_status.connected {
                        ProtectionLevel::Protected
                    } else {
                        ProtectionLevel::Warning
                    },
                    title: "IPv6 Leak".into(),
                    summary: if vpn_status.connected {
                        "Routed via VPN IPv6".into()
                    } else {
                        "Public IPv6 exposed".into()
                    },
                    details: format!("Detected public IPv6: {}.", v6),
                }
            }
        } else {
            LeakVectorStatus {
                status: ProtectionLevel::Protected,
                title: "IPv6 Leak".into(),
                summary: "No IPv6 leak".into(),
                details: "Public IPv6 unreachable or blocked by GeoShield firewall.".into(),
            }
        };

        // 5. Timezone
        #[cfg(windows)]
        let target_tz = active_target
            .map(|t| t.windows_timezone.clone())
            .or_else(|| geo_ip.and_then(|g| g.windows_timezone.clone()));
        #[cfg(not(windows))]
        let target_tz = active_target
            .map(|t| t.iana_timezone.clone())
            .or_else(|| geo_ip.map(|g| g.iana_timezone.clone()));
        let timezone = match &target_tz {
            None => LeakVectorStatus {
                status: ProtectionLevel::Unknown,
                title: "Timezone Sync".into(),
                summary: sys_tz.clone(),
                details: "No target timezone available yet.".into(),
            },
            Some(ttz) if crate::timezone::are_equivalent_timezones(&sys_tz, ttz) => LeakVectorStatus {
                status: ProtectionLevel::Protected,
                title: "Timezone Sync".into(),
                summary: "Matched".into(),
                details: format!("Windows timezone ({}) matches target location.", sys_tz),
            },
            Some(ttz) => LeakVectorStatus {
                status: ProtectionLevel::Leak,
                title: "Timezone Sync".into(),
                summary: "Mismatch".into(),
                details: format!("System is \"{}\" but target expects \"{}\".", sys_tz, ttz),
            },
        };

        let all = [&vpn, &webrtc, &dns, &ipv6, &timezone];
        let overall = if all.iter().any(|v| v.status == ProtectionLevel::Leak) {
            ProtectionLevel::Leak
        } else if all.iter().any(|v| v.status == ProtectionLevel::Warning) {
            ProtectionLevel::Warning
        } else {
            ProtectionLevel::Protected
        };

        LeakReport {
            overall,
            vpn,
            webrtc,
            dns,
            ipv6,
            timezone,
            stun_result: stun_opt,
            system_timezone: sys_tz,
            target_timezone: target_tz,
            checked_at: chrono::Utc::now().to_rfc3339(),
        }
    }

    pub async fn update_settings(&self, partial: serde_json::Value) -> ActionResult {
        let mut reapply = false;
        let mut startup_changed: Option<bool> = None;

        {
            let mut st = self.state.lock().await;
            if let Ok(mut current_val) = serde_json::to_value(&st.settings) {
                if let (Some(curr_obj), Some(patch_obj)) =
                    (current_val.as_object_mut(), partial.as_object())
                {
                    for (k, v) in patch_obj {
                        if k == "startupWithWindows" {
                            startup_changed = v.as_bool();
                        }
                        if matches!(
                            k.as_str(),
                            "autoMode"
                                | "killSwitchEnabled"
                                | "locationSpoofingEnabled"
                                | "webrtcProtectionEnabled"
                                | "webrtcStrictMode"
                                | "timezoneSpoofingEnabled"
                                | "dnsIpProtectionEnabled"
                                | "blockIpv6Leak"
                                | "localeSyncEnabled"
                        ) {
                            reapply = true;
                        }
                        curr_obj.insert(k.clone(), v.clone());
                    }
                }
                if let Ok(updated) = serde_json::from_value::<AppSettings>(current_val) {
                    st.settings = updated;
                    self.save_settings_sync(&st.settings);
                }
            }
        }

        if let Some(startup) = startup_changed {
            protections::set_startup_with_windows(startup);
        }

        self.sync_bridge_payload().await;

        let enabled = { self.state.lock().await.settings.protection_enabled };
        if reapply && enabled {
            return self.apply_all_active_protections().await;
        }

        self.emit_state().await;
        ActionResult::ok("Settings saved.")
    }

    pub async fn apply_manual_override(&self, cfg: ManualOverrideConfig) -> ActionResult {
        {
            let mut st = self.state.lock().await;
            st.settings.manual_override = cfg;
            st.settings.auto_mode = false;
            st.settings.protection_enabled = true;
            st.settings.active_profile_id = None;
            self.save_settings_sync(&st.settings);
        }
        self.apply_all_active_protections().await
    }

    pub async fn run_profile(&self, profile_id: &str) -> ActionResult {
        let profile = {
            let st = self.state.lock().await;
            st.settings
                .profiles
                .iter()
                .find(|p| p.id == profile_id)
                .cloned()
        };

        let Some(p) = profile else {
            return ActionResult::err("Profile not found.");
        };

        {
            let mut st = self.state.lock().await;
            st.settings.active_profile_id = Some(p.id.clone());
            st.settings.auto_mode = p.mode == "auto";
            st.settings.manual_override = p.location.clone();
            st.settings.kill_switch_enabled = p.kill_switch_enabled;
            st.settings.webrtc_strict_mode = p.webrtc_strict_mode;
            st.settings.block_ipv6_leak = p.block_ipv6_leak;
            st.settings.locale_sync_enabled = p.locale_sync_enabled;
            st.settings.dns_ip_protection_enabled = p.dns_ip_protection_enabled;
            st.settings.location_spoofing_enabled = p.location_spoofing_enabled;
            st.settings.timezone_spoofing_enabled = p.timezone_spoofing_enabled;
            st.settings.protection_enabled = true;
            self.save_settings_sync(&st.settings);
        }

        self.add_log(LogSeverity::Info, "Profiles", format!("Activated profile \"{}\".", p.name))
            .await;
        self.apply_all_active_protections().await
    }

    pub async fn save_profile(&self, mut profile: ProtectionProfile) -> ActionResult {
        if profile.name.trim().is_empty() {
            return ActionResult::err("Profile name cannot be empty.");
        }
        if profile.id.trim().is_empty() {
            profile.id = format!("profile-{}", chrono::Utc::now().timestamp_millis());
        }

        {
            let mut st = self.state.lock().await;
            if let Some(existing) = st.settings.profiles.iter_mut().find(|p| p.id == profile.id) {
                *existing = profile.clone();
            } else {
                st.settings.profiles.push(profile.clone());
            }
            self.save_settings_sync(&st.settings);
        }

        self.emit_state().await;
        ActionResult::ok(format!("Saved profile \"{}\".", profile.name))
    }

    pub async fn delete_profile(&self, profile_id: &str) -> ActionResult {
        {
            let mut st = self.state.lock().await;
            if st.settings.profiles.len() <= 1 {
                return ActionResult::err("At least one profile must remain.");
            }
            st.settings.profiles.retain(|p| p.id != profile_id);
            if st.settings.active_profile_id.as_deref() == Some(profile_id) {
                st.settings.active_profile_id = st.settings.profiles.first().map(|p| p.id.clone());
            }
            self.save_settings_sync(&st.settings);
        }
        self.emit_state().await;
        ActionResult::ok("Profile deleted.")
    }

    pub async fn reorder_profiles(&self, ordered_ids: Vec<String>) -> ActionResult {
        {
            let mut st = self.state.lock().await;
            let mut reordered = Vec::with_capacity(st.settings.profiles.len());
            for id in &ordered_ids {
                if let Some(p) = st.settings.profiles.iter().find(|x| &x.id == id).cloned() {
                    reordered.push(p);
                }
            }
            for p in &st.settings.profiles {
                if !reordered.iter().any(|x| x.id == p.id) {
                    reordered.push(p.clone());
                }
            }
            st.settings.profiles = reordered;
            self.save_settings_sync(&st.settings);
        }
        self.emit_state().await;
        ActionResult::ok("Profile order updated.")
    }

    pub async fn unlock_kill_switch(&self) -> ActionResult {
        let _ops = self.ops_lock.lock().await;
        let (snap_opt, is_admin) = {
            let mut st = self.state.lock().await;
            st.kill_switch_engaged = false;
            st.kill_switch_reason = None;
            (st.snapshot.clone(), st.is_admin)
        };

        if let Some(mut snap) = snap_opt {
            protections::disengage_kill_switch(&mut snap, is_admin).await;
            self.save_snapshot_sync(&snap);
            let mut st = self.state.lock().await;
            st.snapshot = Some(snap);
        } else if is_admin {
            // Even without a snapshot, sweep any orphaned GeoShield_KS_* rules!
            let mut dummy = SystemStateSnapshot::default();
            protections::disengage_kill_switch(&mut dummy, is_admin).await;
        }

        self.add_log(LogSeverity::Success, "KillSwitch", "Kill Switch unlocked.").await;
        self.emit_state().await;
        ActionResult::ok("Kill Switch unlocked.")
    }

    pub async fn check_updates(&self) -> ActionResult {
        {
            let mut st = self.state.lock().await;
            st.update_state.status = "checking".into();
            st.update_state.message = "Checking GitHub Releases...".into();
        }
        self.emit_state().await;

        let (next_state, pending, res) = updater::check_for_updates().await;
        {
            let mut st = self.state.lock().await;
            st.update_state = next_state;
            st.pending_release = pending;
        }
        self.emit_state().await;
        res
    }

    pub async fn install_update(self: &Arc<Self>) -> ActionResult {
        let pending = {
            let st = self.state.lock().await;
            st.pending_release.clone()
        };

        let pending = match pending {
            Some(p) => p,
            None => {
                let _ = self.check_updates().await;
                match self.state.lock().await.pending_release.clone() {
                    Some(p) => p,
                    None => return ActionResult::err("No newer update available to install."),
                }
            }
        };

        {
            let mut st = self.state.lock().await;
            st.update_state.status = "downloading".into();
            st.update_state.download_progress = 0;
            st.update_state.message = format!("Downloading v{} ({})...", pending.version, pending.asset_name);
        }
        self.emit_state().await;

        let coord_prog = Arc::clone(self);
        let ver_clone = pending.version.clone();
        let staged = updater::download_and_stage_update(&pending, move |pct| {
            let c = Arc::clone(&coord_prog);
            let v = ver_clone.clone();
            tokio::spawn(async move {
                {
                    let mut st = c.state.lock().await;
                    st.update_state.download_progress = pct;
                    st.update_state.message = format!("Downloading v{} — {}%", v, pct);
                }
                c.emit_state().await;
            });
        })
        .await;

        let staged_path = match staged {
            Ok(p) => p,
            Err(e) => {
                {
                    let mut st = self.state.lock().await;
                    st.update_state.status = "error".into();
                    st.update_state.message = e.clone();
                }
                self.emit_state().await;
                return ActionResult::err(e);
            }
        };

        {
            let mut st = self.state.lock().await;
            st.update_state.status = "installing".into();
            st.update_state.download_progress = 100;
            st.update_state.message = format!("Swapping v{} in-place & relaunching...", pending.version);
        }
        self.emit_state().await;

        // Restore OS defaults cleanly before atomic in-place binary swap & relaunch
        let _ = self.restore_all_original_settings().await;

        if let Err(e) = updater::apply_inplace_swap_and_relaunch(&staged_path, &pending.version) {
            let _ = crate::win_utils::acquire_single_instance_mutex();
            {
                let mut st = self.state.lock().await;
                st.update_state.status = "error".into();
                st.update_state.message = e.clone();
            }
            self.emit_state().await;
            return ActionResult::err(e);
        }

        // Exit old process immediately so new version takes over cleanly
        if let Some(app) = self.app_handle.lock().await.clone() {
            tokio::spawn(async move {
                tokio::time::sleep(std::time::Duration::from_millis(120)).await;
                app.exit(0);
            });
        }

        ActionResult::ok(format!("Updating to v{} in-place...", pending.version))
    }

    pub async fn clear_logs(&self) {
        if let Ok(logger) = self.file_logger.lock() {
            logger.clear();
        }
        {
            let mut st = self.state.lock().await;
            st.logs.clear();
        }
        self.emit_state().await;
    }

    async fn query_live_geoshield_firewall_rules() -> String {
        #[cfg(windows)]
        {
            let res = crate::win_utils::run_exe(
                "powershell.exe",
                &[
                    "-NoProfile",
                    "-NonInteractive",
                    "-WindowStyle",
                    "Hidden",
                    "-Command",
                    "Get-NetFirewallRule -DisplayName 'GeoShield_*' -ErrorAction SilentlyContinue | Select-Object -ExpandProperty DisplayName",
                ],
                4500,
            )
            .await;
            if res.ok {
                let list: Vec<&str> = res
                    .stdout
                    .lines()
                    .map(|l| l.trim())
                    .filter(|l| !l.is_empty())
                    .collect();
                if list.is_empty() {
                    "none".to_string()
                } else {
                    format!("{} rule(s): {}", list.len(), list.join(", "))
                }
            } else {
                format!("(query failed: {})", res.stderr)
            }
        }
        #[cfg(target_os = "linux")]
        {
            let res = crate::win_utils::run_exe("nft", &["list", "table", "inet", "geoshield"], 3000).await;
            if res.ok && !res.stdout.is_empty() {
                res.stdout
            } else {
                "none (table inet geoshield not present)".to_string()
            }
        }
        #[cfg(target_os = "macos")]
        {
            let res = crate::win_utils::run_exe("pfctl", &["-a", "com.geoshield", "-sr"], 3000).await;
            if res.ok && !res.stdout.is_empty() {
                res.stdout
            } else {
                "none (anchor com.geoshield empty)".to_string()
            }
        }
    }

    pub async fn export_logs(&self) -> ActionResult {
        // Collect live diagnostic data concurrently so the exported report is 100% self-contained
        let (raw_live_vpn, vpn_procs, raw_ifaces, live_fw, sys_tz) = tokio::join!(
            detect_vpn_status(),
            detect_running_vpn_processes(),
            collect_sanitized_interface_dump(),
            Self::query_live_geoshield_firewall_rules(),
            protections::get_current_windows_timezone(),
        );
        let (cached_geo, cached_baseline, orig_tz) = {
            let st = self.state.lock().await;
            (
                st.geo_ip.clone(),
                st.baseline_isp_geo.clone(),
                st.snapshot
                    .as_ref()
                    .and_then(|s| s.original_windows_timezone.clone())
                    .or_else(|| st.original_os_timezone.clone()),
            )
        };
        let mut live_vpn = raw_live_vpn;
        if !live_vpn.connected {
            let lower_dump = raw_ifaces.to_lowercase();
            let local_presence = !vpn_procs.is_empty()
                || lower_dump.contains("wiresock")
                || lower_dump.contains("wintun")
                || lower_dump.contains("wireguard")
                || lower_dump.contains("sing-tun");
            apply_transparent_vpn_overlay(
                &mut live_vpn,
                cached_geo.as_ref(),
                cached_baseline.as_ref(),
                orig_tz.as_deref(),
                local_presence,
            );
        }
        let sys_proxy = detect_system_proxy_summary();
        let sys_geo = protections::get_current_geo_id();
        let sys_loc = protections::get_current_locale();

        let (snapshot_section, mem_logs) = {
            let st = self.state.lock().await;
            let s = &st.settings;
            let geo_line = match &st.geo_ip {
                Some(g) => format!(
                    "{} ({}, {} | {} | offset={}) via {} | ipv6={} | isp={}",
                    g.ip,
                    g.city,
                    g.country_code,
                    g.iana_timezone,
                    g.utc_offset,
                    g.provider,
                    g.ipv6.as_deref().unwrap_or("none"),
                    g.isp
                ),
                None => "none".to_string(),
            };
            let target_line = match &st.active_target {
                Some(t) => format!(
                    "source={} | {}, {} | iana={} | winTz={} | geoId={} | locale={}",
                    t.source,
                    t.city,
                    t.country_code,
                    t.iana_timezone,
                    t.windows_timezone,
                    t.windows_geo_id,
                    t.locale
                ),
                None => "none".to_string(),
            };
            let tracked_fw = match &st.snapshot {
                Some(snap) => format!(
                    "{} rule(s): [{}]",
                    snap.created_firewall_rules.len(),
                    snap.created_firewall_rules.join(", ")
                ),
                None => "no active snapshot".to_string(),
            };
            let stun_summary = match &st.leak_report.stun_result {
                Some(sr) => format!(
                    "success={} server={} ip={} latency={}ms err={}",
                    sr.success,
                    sr.server,
                    sr.reflexive_ip.as_deref().unwrap_or("none"),
                    sr.latency_ms,
                    sr.error.as_deref().unwrap_or("none")
                ),
                None => "not run".to_string(),
            };

            let mut adapter_lines = Vec::new();
            for a in &live_vpn.all_adapters {
                adapter_lines.push(format!(
                    "  - [{}] name=\"{}\" | desc=\"{}\" | ipv4=[{}] | ipv6=[{}] | dns=[{}] | reason=\"{}\"",
                    if a.is_vpn { "VPN" } else { "PHYS" },
                    a.name,
                    a.description,
                    a.ipv4_addresses.join(","),
                    a.ipv6_addresses.join(","),
                    a.dns_servers.join(","),
                    a.vpn_reason.as_deref().unwrap_or("none")
                ));
            }
            if adapter_lines.is_empty() {
                adapter_lines.push("  (no active adapters with IP detected)".to_string());
            }

            let header = format!(
                concat!(
                    "========================================================================\r\n",
                    "GeoShield Diagnostic Report\r\n",
                    "========================================================================\r\n",
                    "GeneratedAt : {}\r\n",
                    "AppVersion  : {}\r\n",
                    "OS / Arch   : {} / {}\r\n",
                    "Admin/Root  : {}\r\n",
                    "SystemTZ    : {}\r\n",
                    "SystemGeoID : {:?}\r\n",
                    "SystemLocale: {:?}\r\n",
                    "Bridge      : running={} ({})\r\n",
                    "\r\n--- Settings & State ---\r\n",
                    "Protection  : enabled={} | autoMode={} | waitingForVpn={}\r\n",
                    "KillSwitch  : enabled={} | engaged={} | reason={}\r\n",
                    "Shields     : location={} | timezone={} | locale={} | webrtc={} (strict={}) | dns={} | blockIpv6={}\r\n",
                    "ActiveProf  : {}\r\n",
                    "\r\n--- GeoIP & Target ---\r\n",
                    "GeoIP       : {}\r\n",
                    "Target      : {}\r\n",
                    "\r\n--- VPN Detection & Network Diagnostics ---\r\n",
                    "VPN Status  : connected={} | mode={} | adapter=\"{}\" | desc=\"{}\" | vpn_ipv4={} | vpn_ipv6={} | vpn_dns=[{}]\r\n",
                    "SystemProxy : {}\r\n",
                    "VPN Procs   : {}\r\n",
                    "Parsed Adapters ({}):\r\n{}\r\n",
                    "\r\nSanitized OS Interface Dump:\r\n{}\r\n",
                    "\r\n--- Leak Audit & Firewall ---\r\n",
                    "Overall     : {:?}\r\n",
                    "VPN         : {:?} — {} ({})\r\n",
                    "WebRTC/STUN : {:?} — {} ({}) | STUN: {}\r\n",
                    "DNS         : {:?} — {} ({})\r\n",
                    "IPv6        : {:?} — {} ({})\r\n",
                    "Timezone    : {:?} — {} ({})\r\n",
                    "Tracked FW  : {}\r\n",
                    "Live OS FW  : {}\r\n"
                ),
                chrono::Utc::now().to_rfc3339(),
                crate::models::APP_VERSION,
                std::env::consts::OS,
                std::env::consts::ARCH,
                st.is_admin,
                sys_tz,
                sys_geo,
                sys_loc,
                st.bridge.is_running(),
                st.bridge.url(),
                s.protection_enabled,
                s.auto_mode,
                st.waiting_for_vpn,
                s.kill_switch_enabled,
                st.kill_switch_engaged,
                st.kill_switch_reason.as_deref().unwrap_or("none"),
                s.location_spoofing_enabled,
                s.timezone_spoofing_enabled,
                s.locale_sync_enabled,
                s.webrtc_protection_enabled,
                s.webrtc_strict_mode,
                s.dns_ip_protection_enabled,
                s.block_ipv6_leak,
                s.active_profile_id.as_deref().unwrap_or("none"),
                geo_line,
                target_line,
                live_vpn.connected,
                live_vpn.detection_mode,
                live_vpn.adapter_name.as_deref().unwrap_or("none"),
                live_vpn.adapter_description.as_deref().unwrap_or("none"),
                live_vpn.vpn_ipv4.as_deref().unwrap_or("none"),
                live_vpn.vpn_ipv6.as_deref().unwrap_or("none"),
                live_vpn.vpn_dns_servers.join(","),
                sys_proxy,
                if vpn_procs.is_empty() {
                    "none".to_string()
                } else {
                    vpn_procs.join(", ")
                },
                live_vpn.all_adapters.len(),
                adapter_lines.join("\r\n"),
                raw_ifaces.replace('\n', "\r\n"),
                st.leak_report.overall,
                st.leak_report.vpn.status,
                st.leak_report.vpn.summary,
                st.leak_report.vpn.details,
                st.leak_report.webrtc.status,
                st.leak_report.webrtc.summary,
                st.leak_report.webrtc.details,
                stun_summary,
                st.leak_report.dns.status,
                st.leak_report.dns.summary,
                st.leak_report.dns.details,
                st.leak_report.ipv6.status,
                st.leak_report.ipv6.summary,
                st.leak_report.ipv6.details,
                st.leak_report.timezone.status,
                st.leak_report.timezone.summary,
                st.leak_report.timezone.details,
                tracked_fw,
                live_fw.replace('\n', "\r\n"),
            );

            let mem: Vec<String> = st
                .logs
                .iter()
                .map(|l| format!("[{}] [{:?}] [{}] {}", l.timestamp, l.severity, l.category, l.message))
                .collect();
            (header, mem)
        };

        // Read bounded rotated disk logs (up to last 450 lines across geoshield.prev.log + geoshield.log)
        let disk_logs = self
            .file_logger
            .lock()
            .map(|l| l.read_recent_lines())
            .unwrap_or_default();
        let final_logs = if !disk_logs.is_empty() {
            disk_logs
        } else {
            mem_logs
        };

        let raw_report = format!(
            "{}\r\n--- Activity Log ({} entries; rotated max 512 KB on disk, 7-day retention) ---\r\n{}\r\n",
            snapshot_section,
            final_logs.len(),
            final_logs.join("\r\n")
        );
        let safe_report = redact_user_paths(&raw_report);

        let export_dir = std::env::var("GEOSHIELD_USER_DESKTOP")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .filter(|p| p.exists())
            .or_else(dirs::desktop_dir)
            .unwrap_or_else(|| self.data_dir.clone());
        let filename = format!(
            "GeoShield-Diagnostics-{}.txt",
            chrono::Utc::now().format("%Y%m%d-%H%M%S")
        );
        let path = export_dir.join(&filename);
        match std::fs::write(&path, safe_report) {
            Ok(_) => {
                crate::win_utils::reveal_file(&path);
                ActionResult::ok(format!("Saved diagnostic report: {}", filename))
            }
            Err(e) => ActionResult::err(format!("Failed to export diagnostics: {}", e)),
        }
    }
}

fn load_settings_file(path: &PathBuf) -> AppSettings {
    if let Ok(raw) = std::fs::read_to_string(path) {
        if let Ok(mut parsed) = serde_json::from_str::<AppSettings>(&raw) {
            if parsed.profiles.is_empty() {
                parsed.profiles = default_profiles();
            }
            return parsed;
        }
    }
    AppSettings::default()
}

fn load_snapshot_file(path: &PathBuf) -> Option<SystemStateSnapshot> {
    let raw = std::fs::read_to_string(path).ok()?;
    serde_json::from_str::<SystemStateSnapshot>(&raw).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_geo(ip: &str, city: &str, cc: &str, tz: &str) -> GeoLocationInfo {
        GeoLocationInfo {
            ip: ip.to_string(),
            ipv6: None,
            country: cc.to_string(),
            country_code: cc.to_string(),
            region: String::new(),
            city: city.to_string(),
            latitude: 40.71,
            longitude: -74.01,
            windows_timezone: iana_to_windows_timezone(tz).map(|s| s.to_string()),
            iana_timezone: tz.to_string(),
            utc_offset: "-05:00".to_string(),
            isp: "TestISP".to_string(),
            org: "TestOrg".to_string(),
            asn: "AS12345".to_string(),
            provider: "test".to_string(),
            fetched_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    fn make_isolated_coord(test_name: &str) -> (Arc<Coordinator>, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "geoshield-test-{}-{}",
            test_name,
            rand::random::<u32>()
        ));
        let _ = std::fs::create_dir_all(&dir);
        let coord = Coordinator::new_in_dir(dir.clone());
        (coord, dir)
    }

    #[test]
    fn dual_stack_ip_flap_same_city_never_triggers_firewall_or_dns_churn() {
        // Exact regression caught in production logs: v2RayTun alternating between IPv4 and IPv6
        // in the same city every 16s previously triggered full firewall rebuild + /flushdns!
        let v4 = sample_geo("135.136.3.74", "New York City", "US", "America/New_York");
        let v6 = sample_geo(
            "2a0d:5600:281:5b67:3913:33a:c7c9:1204",
            "New York City",
            "US",
            "America/New_York",
        );
        assert_eq!(
            Coordinator::classify_geo_ip_change(Some(&v4), &v6),
            GeoResyncScope::None,
            "Dual-stack IPv4<->IPv6 flip in the same city must NOT trigger resync/churn!"
        );
        assert_eq!(
            Coordinator::classify_geo_ip_change(Some(&v6), &v4),
            GeoResyncScope::None
        );
    }

    #[test]
    fn vpn_city_or_country_change_uses_location_only_sync() {
        let ny = sample_geo("135.136.3.74", "New York City", "US", "America/New_York");
        let fra = sample_geo("193.108.117.141", "Frankfurt am Main", "DE", "Europe/Berlin");
        let chi = sample_geo("198.51.100.10", "Chicago", "US", "America/Chicago");
        assert_eq!(
            Coordinator::classify_geo_ip_change(Some(&ny), &fra),
            GeoResyncScope::LocationOnly
        );
        assert_eq!(
            Coordinator::classify_geo_ip_change(Some(&ny), &chi),
            GeoResyncScope::LocationOnly
        );
    }

    #[test]
    fn kill_switch_always_self_heals_when_vpn_connected() {
        assert!(Coordinator::should_auto_unlock_kill_switch(true, true));
        assert!(!Coordinator::should_auto_unlock_kill_switch(true, false));
        assert!(!Coordinator::should_auto_unlock_kill_switch(false, true));
        assert!(!Coordinator::should_auto_unlock_kill_switch(false, false));
    }

    #[test]
    fn stale_pre_vpn_baseline_geo_is_detected_and_never_poisons_sync() {
        let ir = sample_geo("86.55.234.67", "Tehran", "IR", "Asia/Tehran");
        let de = sample_geo("202.78.173.36", "Eschborn", "DE", "Europe/Berlin");
        assert!(Coordinator::is_stale_baseline_geo(Some(&ir), Some(&ir)));
        assert!(!Coordinator::is_stale_baseline_geo(Some(&de), Some(&ir)));
        assert!(!Coordinator::is_stale_baseline_geo(None, Some(&ir)));
        assert!(!Coordinator::is_stale_baseline_geo(Some(&de), None));
    }

    #[tokio::test]
    async fn refresh_all_never_deadlocks_and_stays_isolated() {
        let (coord, tmp_dir) = make_isolated_coord("refresh-deadlock");
        let res = tokio::time::timeout(
            std::time::Duration::from_secs(20),
            coord.refresh_all(false),
        )
        .await;
        assert!(res.is_ok(), "Coordinator::refresh_all deadlocked!");
        let state = coord.build_dashboard_state().await;
        assert!(!state.is_busy, "is_busy should be false after refresh_all");

        // Verify unlock_kill_switch & add_log never deadlock with ops_lock/state/file_logger
        let ks_res = tokio::time::timeout(
            std::time::Duration::from_secs(10),
            coord.unlock_kill_switch(),
        )
        .await;
        assert!(ks_res.is_ok(), "Coordinator::unlock_kill_switch deadlocked!");
        let _ = std::fs::remove_dir_all(&tmp_dir);
    }
}
