use crate::models::{ActionResult, ActiveLocationTarget, SystemStateSnapshot, VpnStatus};
use crate::win_utils::{run_exe, run_exe_sync};
use futures_util::future::join_all;
use std::path::{Path, PathBuf};
use tokio::sync::Mutex;

static PF_RELOAD_LOCK: Mutex<()> = Mutex::const_new(());

const CHROMIUM_MACOS_DOMAINS: &[(&str, &str)] = &[
    ("/Library/Preferences/com.google.Chrome", "/Applications/Google Chrome.app"),
    ("/Library/Preferences/org.chromium.Chromium", "/Applications/Chromium.app"),
    ("/Library/Preferences/com.microsoft.Edge", "/Applications/Microsoft Edge.app"),
    ("/Library/Preferences/com.brave.Browser", "/Applications/Brave Browser.app"),
    ("/Library/Preferences/com.vivaldi.Vivaldi", "/Applications/Vivaldi.app"),
];

pub const ECS_FREE_DOH_MODE: &str = "automatic";
pub const ECS_FREE_DOH_TEMPLATES: &str =
    "https://1.1.1.1/dns-query{?dns} https://1.0.0.1/dns-query{?dns}";
pub const FIREFOX_TRR_MODE: u32 = 2; // TRR-first with graceful VPN DNS fallback (NEVER mode 3!)
pub const FIREFOX_DOH_URI: &str = "https://mozilla.cloudflare-dns.com/dns-query";
const FIREFOX_APP_DIR: &str = "/Applications/Firefox.app";
const FIREFOX_POLICY_FILE: &str =
    "/Applications/Firefox.app/Contents/Resources/distribution/policies.json";
const GEOSHIELD_FIREFOX_MARKER: &str = "GeoShield_Managed_Policy";

const PF_ANCHOR: &str = "com.geoshield";
const PF_MAIN_CONF: &str = "/tmp/geoshield-pf-main.conf";
const PF_ANCHOR_CONF: &str = "/tmp/geoshield-pf-anchor.conf";
const PF_WEBRTC_CONF: &str = "/tmp/geoshield-pf-webrtc.conf";
const PF_DNS_CONF: &str = "/tmp/geoshield-pf-dns.conf";
const PF_KS_CONF: &str = "/tmp/geoshield-pf-killswitch.conf";
const STUN_PORTS_PF: &str = "{ 3478, 3479, 5349, 19302:19309 }";

fn write_file_if_changed(path: &Path, content: &str) {
    if let Ok(existing) = std::fs::read_to_string(path) {
        if existing == content {
            return;
        }
    }
    let _ = std::fs::write(path, content);
}

// ============================================================================
// Timezone, GeoID & Locale (Native macOS systemsetup + AppleLocale)
// ============================================================================

pub async fn get_current_windows_timezone() -> String {
    crate::timezone::get_current_windows_timezone().await
}

pub fn get_current_geo_id() -> Option<i32> {
    None
}

pub fn get_current_locale() -> Option<String> {
    if let Ok(out) = std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLocale"])
        .output()
    {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Some(s);
            }
        }
    }
    std::env::var("LANG").ok().filter(|s| !s.trim().is_empty())
}

pub async fn apply_timezone(
    target_iana_tz: &str,
    utc_offset_hint: Option<&str>,
    is_admin: bool,
    snapshot: &mut SystemStateSnapshot,
) -> (ActionResult, Option<String>) {
    let current = get_current_windows_timezone().await;
    if snapshot.original_windows_timezone.is_none() && current != "Unknown" {
        snapshot.original_windows_timezone = Some(current.clone());
    }
    if current.eq_ignore_ascii_case(target_iana_tz) {
        return (
            ActionResult::ok(format!("Timezone already {}.", current)),
            Some(current),
        );
    }
    match crate::timezone::set_system_timezone_reliable(target_iana_tz, utc_offset_hint).await {
        Ok(applied) => (
            ActionResult::ok(format!("Timezone changed: \"{}\" -> \"{}\".", current, applied)),
            Some(applied),
        ),
        Err(_err) if !is_admin => (
            ActionResult::needs_admin(
                "Administrator privileges required to change macOS system timezone.",
            ),
            None,
        ),
        Err(err) => (ActionResult::err(err), None),
    }
}

pub fn apply_region_and_locale(
    target: &ActiveLocationTarget,
    sync_locale: bool,
    snapshot: &mut SystemStateSnapshot,
) -> ActionResult {
    if snapshot.original_locale.is_none() {
        snapshot.original_locale = get_current_locale();
    }

    if sync_locale
        && target.locale.contains('-')
        && target
            .locale
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        let mac_locale = target.locale.replace('-', "_");
        let _ = run_exe_sync("defaults", &["write", "-g", "AppleLocale", "-string", &mac_locale]);
    }

    ActionResult::ok(format!("Region metadata aligned to {}.", target.country))
}

pub async fn restore_timezone_and_locale(snapshot: &SystemStateSnapshot, is_admin: bool) {
    if is_admin {
        if let Some(ref orig_tz) = snapshot.original_windows_timezone {
            let current = get_current_windows_timezone().await;
            if !current.eq_ignore_ascii_case(orig_tz) {
                let _ = crate::timezone::set_system_timezone_reliable(orig_tz, None).await;
            }
        }
    }
    if let Some(ref orig_loc) = snapshot.original_locale {
        if !orig_loc.is_empty()
            && orig_loc
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-@".contains(c))
        {
            let _ = run_exe(
                "defaults",
                &["write", "-g", "AppleLocale", "-string", orig_loc],
                3000,
            )
            .await;
        }
    }
}

// ============================================================================
// Location Spoofing (macOS metadata & desktop bridge alignment)
// ============================================================================

fn active_location_file() -> PathBuf {
    std::env::var("GEOSHIELD_USER_CONFIG_HOME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .or_else(dirs::config_dir)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("GeoShield")
        .join("active-location.json")
}

pub fn enable_location_spoof(
    target: &ActiveLocationTarget,
    _is_admin: bool,
    _snapshot: &mut SystemStateSnapshot,
) -> ActionResult {
    let path = active_location_file();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(target) {
        let _ = std::fs::write(&path, json);
    }
    ActionResult::ok(format!(
        "Location spoofed to {}, {}.",
        target.city, target.country_code
    ))
}

pub fn restore_location_spoof(_snapshot: &SystemStateSnapshot, _is_admin: bool) {
    let _ = std::fs::remove_file(active_location_file());
}

// ============================================================================
// macOS Atomic Firewall Engine (`pfctl` anchor `com.geoshield`, never edits /etc/pf.conf)
// ============================================================================

fn is_safe_iface(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-.:".contains(c))
}

fn assemble_pf_anchor_rules() -> String {
    let mut combined = String::new();
    for part in [PF_WEBRTC_CONF, PF_DNS_CONF, PF_KS_CONF] {
        if let Ok(content) = std::fs::read_to_string(part) {
            let trimmed = content.trim();
            if !trimmed.is_empty() {
                combined.push_str(trimmed);
                combined.push('\n');
            }
        }
    }
    combined
}

async fn reload_pf_anchor() -> bool {
    let _guard = PF_RELOAD_LOCK.lock().await;
    let rules = assemble_pf_anchor_rules();
    if rules.trim().is_empty() {
        let _ = run_exe("pfctl", &["-a", PF_ANCHOR, "-F", "all"], 3000).await;
        let _ = run_exe("pfctl", &["-f", "/etc/pf.conf"], 3000).await;
        for f in [PF_MAIN_CONF, PF_ANCHOR_CONF, PF_WEBRTC_CONF, PF_DNS_CONF, PF_KS_CONF] {
            let _ = std::fs::remove_file(f);
        }
        return true;
    }

    if std::fs::write(PF_ANCHOR_CONF, &rules).is_err() {
        return false;
    }
    let main_conf = format!(
        "include \"/etc/pf.conf\"\nanchor \"{}\"\nload anchor \"{}\" from \"{}\"\n",
        PF_ANCHOR, PF_ANCHOR, PF_ANCHOR_CONF
    );
    if std::fs::write(PF_MAIN_CONF, &main_conf).is_err() {
        return false;
    }

    let load_res = run_exe("pfctl", &["-f", PF_MAIN_CONF], 3500).await;
    if !load_res.ok {
        return false;
    }
    let _ = run_exe("pfctl", &["-e"], 2500).await;
    true
}

pub fn flush_pf_anchor_sync() {
    let _ = run_exe_sync("pfctl", &["-a", PF_ANCHOR, "-F", "all"]);
    let _ = run_exe_sync("pfctl", &["-f", "/etc/pf.conf"]);
    for f in [PF_MAIN_CONF, PF_ANCHOR_CONF, PF_WEBRTC_CONF, PF_DNS_CONF, PF_KS_CONF] {
        let _ = std::fs::remove_file(f);
    }
}

pub async fn remove_firewall_rules_matching(
    snapshot: &mut SystemStateSnapshot,
    predicate: impl Fn(&str) -> bool,
) {
    let remove_webrtc = snapshot
        .created_firewall_rules
        .iter()
        .any(|r| r.starts_with("GeoShield_WebRTC_") && predicate(r));
    let remove_dns = snapshot.created_firewall_rules.iter().any(|r| {
        (r.starts_with("GeoShield_DNS_") || r == "GeoShield_IPv6_Block_Outbound") && predicate(r)
    });
    let remove_ks = snapshot
        .created_firewall_rules
        .iter()
        .any(|r| r.starts_with("GeoShield_KS_") && predicate(r));

    if remove_webrtc {
        let _ = std::fs::remove_file(PF_WEBRTC_CONF);
    }
    if remove_dns {
        let _ = std::fs::remove_file(PF_DNS_CONF);
    }
    if remove_ks {
        let _ = std::fs::remove_file(PF_KS_CONF);
    }
    snapshot.created_firewall_rules.retain(|r| !predicate(r));
    let _ = reload_pf_anchor().await;
}

// ============================================================================
// WebRTC Protection (macOS Managed Browser Preferences + pf STUN block)
// ============================================================================

fn plist_exists(domain: &str) -> bool {
    Path::new(&format!("{}.plist", domain)).exists()
}

fn defaults_key_exists(domain: &str, key: &str) -> bool {
    if !plist_exists(domain) {
        return false;
    }
    std::process::Command::new("defaults")
        .args(["read", domain, key])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub fn is_webrtc_policy_active() -> bool {
    CHROMIUM_MACOS_DOMAINS
        .iter()
        .any(|(domain, _)| defaults_key_exists(domain, "WebRtcIPHandling"))
        || std::fs::read_to_string(FIREFOX_POLICY_FILE)
            .map(|c| c.contains(GEOSHIELD_FIREFOX_MARKER))
            .unwrap_or(false)
}

pub fn remove_browser_policy_files_sync() {
    for (domain, _) in CHROMIUM_MACOS_DOMAINS {
        if !plist_exists(domain) {
            continue;
        }
        let _ = run_exe_sync("defaults", &["delete", domain, "WebRtcIPHandling"]);
        let _ = run_exe_sync("defaults", &["delete", domain, "BuiltInDnsClientEnabled"]);
        let _ = run_exe_sync("defaults", &["delete", domain, "DnsOverHttpsMode"]);
        let _ = run_exe_sync("defaults", &["delete", domain, "DnsOverHttpsTemplates"]);
    }
    if let Ok(content) = std::fs::read_to_string(FIREFOX_POLICY_FILE) {
        if content.contains(GEOSHIELD_FIREFOX_MARKER) {
            let _ = std::fs::remove_file(FIREFOX_POLICY_FILE);
        }
    }
}

pub fn restore_browser_doh_policies(_snapshot: &SystemStateSnapshot) {
    for (domain, _) in CHROMIUM_MACOS_DOMAINS {
        if !plist_exists(domain) {
            continue;
        }
        let _ = run_exe_sync("defaults", &["delete", domain, "BuiltInDnsClientEnabled"]);
        let _ = run_exe_sync("defaults", &["delete", domain, "DnsOverHttpsMode"]);
        let _ = run_exe_sync("defaults", &["delete", domain, "DnsOverHttpsTemplates"]);
    }
}

pub fn is_ecs_free_doh_policy_active() -> bool {
    CHROMIUM_MACOS_DOMAINS
        .iter()
        .any(|(domain, _)| defaults_key_exists(domain, "DnsOverHttpsMode"))
}

pub async fn enable_webrtc_protection(
    strict_mode: bool,
    vpn_status: &VpnStatus,
    is_admin: bool,
    snapshot: &mut SystemStateSnapshot,
) -> ActionResult {
    if !is_admin {
        return ActionResult::needs_admin(
            "Run with Administrator privileges for OS-level WebRTC protection.",
        );
    }

    let policy_val = if strict_mode {
        "disable_non_proxied_udp"
    } else {
        "default_public_interface_only"
    };

    let webrtc_futs = CHROMIUM_MACOS_DOMAINS
        .iter()
        .filter(|(domain, app_path)| {
            *domain == "/Library/Preferences/com.google.Chrome" || Path::new(app_path).exists()
        })
        .map(|&(domain, _)| async move {
            let _ = run_exe(
                "defaults",
                &["write", domain, "WebRtcIPHandling", "-string", policy_val],
                2500,
            )
            .await;
        });
    let _ = join_all(webrtc_futs).await;

    // Firefox managed policy (only if Firefox.app is installed; never clobber third-party policies)
    if Path::new(FIREFOX_APP_DIR).exists() {
        let ff_path = Path::new(FIREFOX_POLICY_FILE);
        let can_write_ff = !ff_path.exists()
            || std::fs::read_to_string(ff_path)
                .map(|c| c.contains(GEOSHIELD_FIREFOX_MARKER))
                .unwrap_or(false);
        if can_write_ff {
            if let Some(parent) = ff_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let ff_json = serde_json::json!({
                "policies": {
                    "_comment": GEOSHIELD_FIREFOX_MARKER,
                    "Preferences": {
                        "media.peerconnection.ice.default_address_only": { "Value": true, "Status": "locked" },
                        "media.peerconnection.ice.no_host": { "Value": true, "Status": "locked" },
                        "media.peerconnection.ice.proxy_only_if_behind_proxy": { "Value": strict_mode, "Status": "locked" },
                        "network.trr.mode": { "Value": FIREFOX_TRR_MODE, "Status": "locked" },
                        "network.trr.uri": { "Value": FIREFOX_DOH_URI, "Status": "locked" },
                        "network.trr.bootstrapAddr": { "Value": "1.1.1.1", "Status": "locked" }
                    }
                }
            });
            if let Ok(text) = serde_json::to_string_pretty(&ff_json) {
                write_file_if_changed(ff_path, &text);
            }
        }
    }

    snapshot
        .created_firewall_rules
        .retain(|r| !r.starts_with("GeoShield_WebRTC_"));

    let mut pf_lines: Vec<String> = Vec::new();
    if strict_mode || !vpn_status.connected {
        pf_lines.push(format!(
            "block drop out quick proto {{ udp, tcp }} to any port {}",
            STUN_PORTS_PF
        ));
        snapshot.add_firewall_rule_name("GeoShield_WebRTC_Block_STUN_Global");
    } else {
        for adapter in &vpn_status.physical_adapters {
            if !is_safe_iface(&adapter.name) {
                continue;
            }
            pf_lines.push(format!(
                "block drop out quick on {} proto udp to any port {}",
                adapter.name, STUN_PORTS_PF
            ));
            snapshot.add_firewall_rule_name(&format!("GeoShield_WebRTC_Block_STUN_{}", adapter.name));
        }
    }

    let _ = std::fs::write(PF_WEBRTC_CONF, pf_lines.join("\n"));
    let _ = reload_pf_anchor().await;

    ActionResult::ok(format!("WebRTC protection enabled ({}).", policy_val))
}

pub async fn disable_and_restore_webrtc(snapshot: &mut SystemStateSnapshot, is_admin: bool) {
    if !is_admin {
        return;
    }
    remove_browser_policy_files_sync();
    remove_firewall_rules_matching(snapshot, |r| r.starts_with("GeoShield_WebRTC_")).await;
}

// ============================================================================
// DNS & IPv6 Leak Protection (Zero-ECS Browser DoH + IPv6 pf block)
// ============================================================================
// NOTE: macOS does NOT suffer from Windows's Smart Multi-Homed Name Resolution bug,
// and `pf` cannot scope rules per-browser executable like Windows Firewall.
// Blanket system-wide `port 53` blocking breaks normal OS/CLI/non-root DNS resolution.
// Therefore macOS DNS protection enforces Zero-ECS encrypted DoH in browsers (automatic
// fallback) and blocks IPv6 leaks on IPv4-only VPNs — NEVER breaking normal OS DNS!

pub fn is_smart_multihomed_disabled() -> bool {
    is_ecs_free_doh_policy_active()
}

async fn flush_macos_dns_cache() {
    let _ = tokio::join!(
        run_exe("dscacheutil", &["-flushcache"], 2000),
        run_exe("killall", &["-HUP", "mDNSResponder"], 2000),
    );
}

pub async fn enable_dns_ip_protection(
    block_ipv6_leak: bool,
    vpn_status: &VpnStatus,
    is_admin: bool,
    snapshot: &mut SystemStateSnapshot,
) -> ActionResult {
    if !is_admin {
        return ActionResult::needs_admin(
            "Run with Administrator privileges for DNS & IPv6 protection.",
        );
    }

    // Enforce ECS-free encrypted DoH (Cloudflare IP literals 1.1.1.1 / 1.0.0.1) in macOS Chromium
    // browsers using "automatic" mode (DoH-first with graceful VPN DNS fallback — never hard-bricks!).
    if vpn_status.connected {
        let doh_futs = CHROMIUM_MACOS_DOMAINS
            .iter()
            .filter(|(domain, app_path)| {
                *domain == "/Library/Preferences/com.google.Chrome" || Path::new(app_path).exists()
            })
            .map(|(domain, _)| async move {
                let _ = run_exe(
                    "defaults",
                    &["write", domain, "BuiltInDnsClientEnabled", "-bool", "true"],
                    2500,
                )
                .await;
                let _ = run_exe(
                    "defaults",
                    &["write", domain, "DnsOverHttpsMode", "-string", ECS_FREE_DOH_MODE],
                    2500,
                )
                .await;
                let _ = run_exe(
                    "defaults",
                    &[
                        "write",
                        domain,
                        "DnsOverHttpsTemplates",
                        "-string",
                        ECS_FREE_DOH_TEMPLATES,
                    ],
                    2500,
                )
                .await;
            });
        let _ = join_all(doh_futs).await;
    } else {
        restore_browser_doh_policies(snapshot);
    }

    snapshot
        .created_firewall_rules
        .retain(|r| !r.starts_with("GeoShield_DNS_") && r != "GeoShield_IPv6_Block_Outbound");

    let mut pf_lines: Vec<String> = Vec::new();
    if block_ipv6_leak && vpn_status.connected && vpn_status.vpn_ipv6.is_none() {
        pf_lines.push("block drop out quick inet6 to 2000::/3".to_string());
        snapshot.add_firewall_rule_name("GeoShield_IPv6_Block_Outbound");
    }

    if pf_lines.is_empty() {
        let _ = std::fs::remove_file(PF_DNS_CONF);
    } else {
        let _ = std::fs::write(PF_DNS_CONF, pf_lines.join("\n"));
    }
    let _ = reload_pf_anchor().await;
    flush_macos_dns_cache().await;

    ActionResult::ok("macOS Zero-ECS DoH & IPv6 leak protection applied (normal OS DNS preserved).")
}

pub async fn disable_and_restore_dns_ip(snapshot: &mut SystemStateSnapshot, is_admin: bool) {
    if !is_admin {
        return;
    }
    restore_browser_doh_policies(snapshot);
    remove_firewall_rules_matching(snapshot, |r| {
        r.starts_with("GeoShield_DNS_") || r == "GeoShield_IPv6_Block_Outbound"
    })
    .await;
    flush_macos_dns_cache().await;
}

// ============================================================================
// Wi-Fi-Safe Kill Switch (Atomic pf anchor — NEVER breaks Wi-Fi/DHCP/VPN!)
// ============================================================================

pub async fn heal_stale_firewall_state(is_admin: bool) {
    if !is_admin {
        return;
    }
    let _ = run_exe("pfctl", &["-a", PF_ANCHOR, "-F", "all"], 3000).await;
    let _ = run_exe("pfctl", &["-f", "/etc/pf.conf"], 3000).await;
    for f in [PF_MAIN_CONF, PF_ANCHOR_CONF, PF_WEBRTC_CONF, PF_DNS_CONF, PF_KS_CONF] {
        let _ = std::fs::remove_file(f);
    }
}

pub async fn engage_kill_switch(
    vpn_status: &VpnStatus,
    is_admin: bool,
    snapshot: &mut SystemStateSnapshot,
) -> ActionResult {
    if !is_admin {
        return ActionResult::needs_admin("Administrator privileges required for Kill Switch.");
    }

    // Lift physical-NIC DNS & IPv6 rules temporarily so VPN clients can ALWAYS resolve & reconnect!
    remove_firewall_rules_matching(snapshot, |r| {
        r.starts_with("GeoShield_KS_")
            || r.starts_with("GeoShield_DNS_")
            || r == "GeoShield_IPv6_Block_Outbound"
    })
    .await;

    let mut pf_lines: Vec<String> = Vec::new();
    let mut applied = 0usize;
    for adapter in &vpn_status.physical_adapters {
        if !is_safe_iface(&adapter.name) {
            continue;
        }
        // Block outbound STUN/WebRTC & HTTP/3 QUIC (UDP 443) on physical NICs while preserving
        // LAN, DHCP, DNS 53, and TCP/UDP VPN reconnect tunnels!
        pf_lines.push(format!(
            "block drop out quick on {} proto udp to any port {}",
            adapter.name, STUN_PORTS_PF
        ));
        pf_lines.push(format!(
            "block drop out quick on {} proto udp to any port 443",
            adapter.name
        ));
        snapshot.add_firewall_rule_name(&format!("GeoShield_KS_STUN_{}", adapter.name));
        snapshot.add_firewall_rule_name(&format!("GeoShield_KS_QUIC_{}", adapter.name));
        applied += 2;
    }

    let _ = std::fs::write(PF_KS_CONF, pf_lines.join("\n"));
    let _ = reload_pf_anchor().await;

    ActionResult::ok(format!(
        "macOS Kill Switch active ({} pf rule(s)) — Wi-Fi, DHCP, DNS & VPN reconnect allowed.",
        applied
    ))
}

pub async fn disengage_kill_switch(snapshot: &mut SystemStateSnapshot, is_admin: bool) {
    if !is_admin {
        return;
    }
    let _ = std::fs::remove_file(PF_KS_CONF);
    snapshot
        .created_firewall_rules
        .retain(|r| !r.starts_with("GeoShield_KS_"));
    let _ = reload_pf_anchor().await;
}

// ============================================================================
// Startup with macOS (User LaunchAgent plist)
// ============================================================================

pub fn set_startup_with_windows(enabled: bool) {
    let home = std::env::var("GEOSHIELD_USER_HOME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."));

    let plist_path = home
        .join("Library")
        .join("LaunchAgents")
        .join("com.geoshield.privacy.plist");

    if enabled {
        if let Some(parent) = plist_path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let exe = std::env::current_exe()
            .ok()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_else(|| "/Applications/GeoShield.app/Contents/MacOS/geoshield".to_string());

        let plist = format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
<plist version=\"1.0\">\n\
<dict>\n\
  <key>Label</key>\n\
  <string>com.geoshield.privacy</string>\n\
  <key>ProgramArguments</key>\n\
  <array>\n\
    <string>{}</string>\n\
  </array>\n\
  <key>RunAtLoad</key>\n\
  <true/>\n\
</dict>\n\
</plist>\n",
            exe
        );
        let _ = std::fs::write(&plist_path, plist);
    } else {
        let _ = std::fs::remove_file(&plist_path);
    }
}

#[cfg(test)]
mod regression_tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn macos_doh_policy_never_bricks_browsers_with_strict_secure_mode_or_hostname_bootstrap() {
        assert_eq!(
            ECS_FREE_DOH_MODE, "automatic",
            "macOS Chromium DoH must use 'automatic' (DoH-first with VPN DNS fallback), NEVER strict 'secure'!"
        );
        assert_eq!(
            FIREFOX_TRR_MODE, 2,
            "macOS Firefox TRR must use mode 2 (TRR-first with fallback), NEVER strict mode 3!"
        );
        let templates: Vec<&str> = ECS_FREE_DOH_TEMPLATES.split_whitespace().collect();
        assert!(!templates.is_empty());
        for tpl in templates {
            assert!(
                tpl.starts_with("https://") && tpl.ends_with("/dns-query{?dns}"),
                "Invalid DoH template: {}",
                tpl
            );
            let host = tpl
                .trim_start_matches("https://")
                .split('/')
                .next()
                .unwrap_or("");
            assert!(
                host.parse::<Ipv4Addr>().is_ok(),
                "DoH template host '{}' must be an IPv4 literal!",
                host
            );
        }
    }

    #[test]
    fn macos_never_blocks_system_wide_port_53_breaking_normal_dns_resolution() {
        let code: String = include_str!("protections_macos.rs")
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .take_while(|l| !l.trim_start().starts_with("#[cfg(test)]"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            !code.contains("port 53"),
            "macOS pf must NEVER block port 53 system-wide!"
        );
    }
}
