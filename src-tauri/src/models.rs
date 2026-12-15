use serde::{Deserialize, Serialize};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ProtectionLevel {
    Protected,
    Warning,
    Leak,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum LogSeverity {
    Info,
    Success,
    Warn,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GeoLocationInfo {
    pub ip: String,
    pub ipv6: Option<String>,
    pub country: String,
    pub country_code: String,
    pub region: String,
    pub city: String,
    pub latitude: f64,
    pub longitude: f64,
    pub iana_timezone: String,
    pub windows_timezone: Option<String>,
    pub utc_offset: String,
    pub isp: String,
    pub org: String,
    pub asn: String,
    pub provider: String,
    pub fetched_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocationPreset {
    pub id: String,
    pub label: String,
    pub country: String,
    pub country_code: String,
    pub city: String,
    pub latitude: f64,
    pub longitude: f64,
    pub iana_timezone: String,
    pub windows_timezone: String,
    pub locale: String,
    pub windows_geo_id: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveLocationTarget {
    pub source: String, // "vpn-auto" | "manual-preset" | "manual-custom"
    pub country: String,
    pub country_code: String,
    pub city: String,
    pub latitude: f64,
    pub longitude: f64,
    pub iana_timezone: String,
    pub windows_timezone: String,
    pub locale: String,
    pub windows_geo_id: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkAdapterSummary {
    pub name: String,
    pub description: String,
    pub status: String,
    pub ipv4_addresses: Vec<String>,
    pub ipv6_addresses: Vec<String>,
    pub dns_servers: Vec<String>,
    pub is_vpn: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vpn_reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VpnStatus {
    pub connected: bool,
    /// `"tunnel"` (TUN/TAP/WireGuard/OpenVPN/Wintun/UTUN), `"proxy"` (active OS System Proxy),
    /// `"transparent"` (NDIS/WFP transparent VPN like WireSock or upstream router/hotspot VPN),
    /// or `"none"`.
    #[serde(default = "default_detection_mode")]
    pub detection_mode: String,
    pub adapter_name: Option<String>,
    pub adapter_description: Option<String>,
    pub vpn_ipv4: Option<String>,
    pub vpn_ipv6: Option<String>,
    pub vpn_dns_servers: Vec<String>,
    pub vpn_process_paths: Vec<String>,
    pub physical_adapters: Vec<NetworkAdapterSummary>,
    pub all_adapters: Vec<NetworkAdapterSummary>,
    pub checked_at: String,
}

fn default_detection_mode() -> String {
    "none".to_string()
}

impl Default for VpnStatus {
    fn default() -> Self {
        Self {
            connected: false,
            detection_mode: "none".to_string(),
            adapter_name: None,
            adapter_description: None,
            vpn_ipv4: None,
            vpn_ipv6: None,
            vpn_dns_servers: Vec::new(),
            vpn_process_paths: Vec::new(),
            physical_adapters: Vec::new(),
            all_adapters: Vec::new(),
            checked_at: chrono::Utc::now().to_rfc3339(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StunProbeResult {
    pub success: bool,
    pub server: String,
    pub reflexive_ip: Option<String>,
    pub reflexive_port: Option<u16>,
    pub latency_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeakVectorStatus {
    pub status: ProtectionLevel,
    pub title: String,
    pub summary: String,
    pub details: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeakReport {
    pub overall: ProtectionLevel,
    pub vpn: LeakVectorStatus,
    pub webrtc: LeakVectorStatus,
    pub dns: LeakVectorStatus,
    pub ipv6: LeakVectorStatus,
    pub timezone: LeakVectorStatus,
    pub stun_result: Option<StunProbeResult>,
    pub system_timezone: String,
    pub target_timezone: Option<String>,
    pub checked_at: String,
}

impl Default for LeakReport {
    fn default() -> Self {
        let unknown = |title: &str| LeakVectorStatus {
            status: ProtectionLevel::Unknown,
            title: title.to_string(),
            summary: "Checking...".to_string(),
            details: "Run leak test or wait for initial scan.".to_string(),
        };
        Self {
            overall: ProtectionLevel::Unknown,
            vpn: unknown("VPN Tunnel"),
            webrtc: unknown("WebRTC / STUN"),
            dns: unknown("DNS Routing"),
            ipv6: unknown("IPv6 Leak"),
            timezone: unknown("Timezone Sync"),
            stun_result: None,
            system_timezone: "Unknown".to_string(),
            target_timezone: None,
            checked_at: chrono::Utc::now().to_rfc3339(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualOverrideConfig {
    pub preset_id: Option<String>,
    pub country: String,
    pub country_code: String,
    pub city: String,
    pub latitude: f64,
    pub longitude: f64,
    pub iana_timezone: String,
    pub locale: String,
}

impl Default for ManualOverrideConfig {
    fn default() -> Self {
        Self {
            preset_id: Some("ch-zrh".to_string()),
            country: "Switzerland".to_string(),
            country_code: "CH".to_string(),
            city: "Zurich".to_string(),
            latitude: 47.3769,
            longitude: 8.5417,
            iana_timezone: "Europe/Zurich".to_string(),
            locale: "de-CH".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProtectionProfile {
    pub id: String,
    pub name: String,
    pub mode: String, // "auto" | "manual"
    pub location: ManualOverrideConfig,
    pub kill_switch_enabled: bool,
    pub webrtc_strict_mode: bool,
    pub block_ipv6_leak: bool,
    pub locale_sync_enabled: bool,
    pub dns_ip_protection_enabled: bool,
    pub location_spoofing_enabled: bool,
    pub timezone_spoofing_enabled: bool,
}

pub fn default_profiles() -> Vec<ProtectionProfile> {
    vec![
        ProtectionProfile {
            id: "profile-max-privacy".to_string(),
            name: "Max Privacy".to_string(),
            mode: "auto".to_string(),
            location: ManualOverrideConfig::default(),
            kill_switch_enabled: true,
            webrtc_strict_mode: true,
            block_ipv6_leak: true,
            locale_sync_enabled: true,
            dns_ip_protection_enabled: true,
            location_spoofing_enabled: true,
            timezone_spoofing_enabled: true,
        },
        ProtectionProfile {
            id: "profile-balanced".to_string(),
            name: "Balanced".to_string(),
            mode: "auto".to_string(),
            location: ManualOverrideConfig {
                preset_id: Some("us-nyc".to_string()),
                country: "United States".to_string(),
                country_code: "US".to_string(),
                city: "New York".to_string(),
                latitude: 40.7128,
                longitude: -74.006,
                iana_timezone: "America/New_York".to_string(),
                locale: "en-US".to_string(),
            },
            kill_switch_enabled: true,
            webrtc_strict_mode: false,
            block_ipv6_leak: true,
            locale_sync_enabled: false,
            dns_ip_protection_enabled: true,
            location_spoofing_enabled: true,
            timezone_spoofing_enabled: true,
        },
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateState {
    pub status: String, // "idle" | "checking" | "available" | "up-to-date" | "downloading" | "installing" | "error"
    pub current_version: String,
    pub latest_version: Option<String>,
    pub release_notes: Option<String>,
    pub release_url: Option<String>,
    pub download_progress: u8,
    pub message: String,
    pub checked_at: Option<String>,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            status: "idle".to_string(),
            current_version: APP_VERSION.to_string(),
            latest_version: None,
            release_notes: None,
            release_url: None,
            download_progress: 0,
            message: format!("GeoShield v{} ready.", APP_VERSION),
            checked_at: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppSettings {
    pub protection_enabled: bool,
    pub auto_mode: bool,
    pub kill_switch_enabled: bool,
    pub auto_check_updates: bool,
    pub location_spoofing_enabled: bool,
    pub webrtc_protection_enabled: bool,
    pub webrtc_strict_mode: bool,
    pub timezone_spoofing_enabled: bool,
    pub dns_ip_protection_enabled: bool,
    pub block_ipv6_leak: bool,
    pub locale_sync_enabled: bool,
    pub startup_with_windows: bool,
    pub minimize_to_tray: bool,
    pub restore_on_exit: bool,
    pub warn_when_vpn_disconnected: bool,
    pub local_bridge_enabled: bool,
    pub local_bridge_port: u16,
    pub poll_interval_seconds: u64,
    pub manual_override: ManualOverrideConfig,
    pub active_profile_id: Option<String>,
    pub profiles: Vec<ProtectionProfile>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            protection_enabled: true,
            auto_mode: true,
            kill_switch_enabled: true,
            auto_check_updates: true,
            location_spoofing_enabled: true,
            webrtc_protection_enabled: true,
            webrtc_strict_mode: true,
            timezone_spoofing_enabled: true,
            dns_ip_protection_enabled: true,
            block_ipv6_leak: true,
            locale_sync_enabled: true,
            startup_with_windows: false,
            minimize_to_tray: true,
            restore_on_exit: true,
            warn_when_vpn_disconnected: true,
            local_bridge_enabled: true,
            local_bridge_port: 47821,
            poll_interval_seconds: 60,
            manual_override: ManualOverrideConfig::default(),
            active_profile_id: Some("profile-max-privacy".to_string()),
            profiles: default_profiles(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistryBackupEntry {
    pub key_path: String,
    pub value_name: String,
    pub existed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_type: Option<String>, // "REG_SZ" | "REG_DWORD"
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value_data: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct SystemStateSnapshot {
    pub captured_at: String,
    pub original_windows_timezone: Option<String>,
    pub original_geo_id: Option<i32>,
    pub original_locale: Option<String>,
    #[serde(default)]
    pub registry_backups: Vec<RegistryBackupEntry>,
    #[serde(default)]
    pub created_firewall_rules: Vec<String>,
}

impl SystemStateSnapshot {
    pub fn add_registry_backup_once(&mut self, entry: RegistryBackupEntry) {
        let exists = self.registry_backups.iter().any(|b| {
            b.key_path.eq_ignore_ascii_case(&entry.key_path)
                && b.value_name.eq_ignore_ascii_case(&entry.value_name)
        });
        if !exists {
            self.registry_backups.push(entry);
        }
    }

    pub fn add_firewall_rule_name(&mut self, rule_name: &str) {
        if !self.created_firewall_rules.iter().any(|r| r == rule_name) {
            self.created_firewall_rules.push(rule_name.to_string());
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LogEntry {
    pub id: String,
    pub timestamp: String,
    pub severity: LogSeverity,
    pub category: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardState {
    pub is_admin: bool,
    pub is_busy: bool,
    pub kill_switch_engaged: bool,
    pub kill_switch_reason: Option<String>,
    pub waiting_for_vpn: bool,
    pub update_state: UpdateState,
    pub settings: AppSettings,
    pub geo_ip: Option<GeoLocationInfo>,
    pub active_target: Option<ActiveLocationTarget>,
    pub vpn_status: VpnStatus,
    pub leak_report: LeakReport,
    pub has_snapshot: bool,
    pub bridge_running: bool,
    pub bridge_url: String,
    pub logs: Vec<LogEntry>,
    pub presets: Vec<LocationPreset>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionResult {
    pub ok: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_admin: Option<bool>,
}

impl ActionResult {
    pub fn ok(msg: impl Into<String>) -> Self {
        Self {
            ok: true,
            message: msg.into(),
            requires_admin: None,
        }
    }

    pub fn err(msg: impl Into<String>) -> Self {
        Self {
            ok: false,
            message: msg.into(),
            requires_admin: None,
        }
    }

    pub fn needs_admin(msg: impl Into<String>) -> Self {
        Self {
            ok: false,
            message: msg.into(),
            requires_admin: Some(true),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BridgeProfilePayload {
    pub active: bool,
    pub location_spoofing_enabled: bool,
    pub timezone_spoofing_enabled: bool,
    pub locale_sync_enabled: bool,
    pub webrtc_protection_enabled: bool,
    pub webrtc_strict_mode: bool,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub accuracy_meters: u32,
    pub iana_timezone: Option<String>,
    pub country: Option<String>,
    pub country_code: Option<String>,
    pub city: Option<String>,
    pub locale: Option<String>,
    pub updated_at: String,
}
