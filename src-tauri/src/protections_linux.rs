use crate::models::{ActionResult, ActiveLocationTarget, SystemStateSnapshot, VpnStatus};
use crate::win_utils::{run_exe, run_exe_sync};
use std::path::{Path, PathBuf};

const CHROMIUM_POLICY_FILES: &[&str] = &[
    "/etc/opt/chrome/policies/managed/geoshield-webrtc.json",
    "/etc/chromium/policies/managed/geoshield-webrtc.json",
    "/etc/opt/edge/policies/managed/geoshield-webrtc.json",
    "/etc/brave/policies/managed/geoshield-webrtc.json",
    "/etc/vivaldi/policies/managed/geoshield-webrtc.json",
];
const CHROMIUM_DOH_POLICY_FILES: &[&str] = &[
    "/etc/opt/chrome/policies/managed/geoshield-dns.json",
    "/etc/chromium/policies/managed/geoshield-dns.json",
    "/etc/opt/edge/policies/managed/geoshield-dns.json",
    "/etc/brave/policies/managed/geoshield-dns.json",
    "/etc/vivaldi/policies/managed/geoshield-dns.json",
];
pub const ECS_FREE_DOH_MODE: &str = "automatic";
pub const ECS_FREE_DOH_TEMPLATES: &str =
    "https://1.1.1.1/dns-query{?dns} https://1.0.0.1/dns-query{?dns}";
pub const FIREFOX_TRR_MODE: u32 = 2; // TRR-first with graceful VPN DNS fallback (NEVER mode 3!)
pub const FIREFOX_DOH_URI: &str = "https://mozilla.cloudflare-dns.com/dns-query";
const FIREFOX_POLICY_FILE: &str = "/etc/firefox/policies/policies.json";
const GEOSHIELD_FIREFOX_MARKER: &str = "GeoShield_Managed_Policy";

fn write_file_if_changed(path: &Path, content: &str) {
    if let Ok(existing) = std::fs::read_to_string(path) {
        if existing == content {
            return;
        }
    }
    let _ = std::fs::write(path, content);
}

const NFT_TABLE: &str = "geoshield";
const STUN_PORTS_NFT: &str = "{ 3478, 3479, 5349, 19302-19309 }";

// ============================================================================
// Timezone, GeoID & Locale (Native Linux timedatectl + locale)
// ============================================================================

pub async fn get_current_windows_timezone() -> String {
    crate::timezone::get_current_windows_timezone().await
}

pub fn get_current_geo_id() -> Option<i32> {
    None
}

pub fn get_current_locale() -> Option<String> {
    if let Ok(content) = std::fs::read_to_string("/etc/locale.conf") {
        for line in content.lines() {
            if let Some(val) = line.trim().strip_prefix("LANG=") {
                let clean = val.trim().trim_matches('"').trim_matches('\'');
                if !clean.is_empty() {
                    return Some(clean.to_string());
                }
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
                "Root privileges (pkexec/sudo) required to change Linux system timezone.",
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
        && target.locale.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        && crate::win_utils::is_administrator()
    {
        // Convert BCP-47 "de-DE" -> POSIX "de_DE.UTF-8" and only apply if generated on this distro
        let posix = format!("{}.UTF-8", target.locale.replace('-', "_"));
        if let Ok(out) = std::process::Command::new("locale").arg("-a").output() {
            let list = String::from_utf8_lossy(&out.stdout).to_lowercase();
            let check_utf8 = posix.to_lowercase();
            let check_short = format!("{}.utf8", target.locale.replace('-', "_").to_lowercase());
            if list.lines().any(|l| l.trim() == check_utf8 || l.trim() == check_short) {
                let arg = format!("LANG={}", posix);
                let _ = run_exe_sync("localectl", &["set-locale", &arg]);
            }
        }
    }

    ActionResult::ok(format!("Region metadata aligned to {}.", target.country))
}

pub async fn restore_timezone_and_locale(snapshot: &SystemStateSnapshot, is_admin: bool) {
    if !is_admin {
        return;
    }
    if let Some(ref orig_tz) = snapshot.original_windows_timezone {
        let current = get_current_windows_timezone().await;
        if !current.eq_ignore_ascii_case(orig_tz) {
            let _ = crate::timezone::set_system_timezone_reliable(orig_tz, None).await;
        }
    }
    if let Some(ref orig_loc) = snapshot.original_locale {
        if !orig_loc.is_empty()
            && orig_loc
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "._-@".contains(c))
        {
            let arg = format!("LANG={}", orig_loc);
            let _ = run_exe("localectl", &["set-locale", &arg], 3000).await;
        }
    }
}

// ============================================================================
// Location Spoofing (Linux metadata & desktop bridge alignment)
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
    ActionResult::ok(format!("Location spoofed to {}, {}.", target.city, target.country_code))
}

pub fn restore_location_spoof(_snapshot: &SystemStateSnapshot, _is_admin: bool) {
    let _ = std::fs::remove_file(active_location_file());
}

// ============================================================================
// Linux Atomic Firewall Engine (nftables `inet geoshield`, zero global changes)
// ============================================================================

fn is_safe_iface(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "_-.:".contains(c))
}

async fn ensure_nft_table_and_chain(chain: &str) -> bool {
    let r1 = run_exe("nft", &["add", "table", "inet", NFT_TABLE], 3000).await;
    if !r1.ok {
        return false;
    }
    let chain_spec = format!(
        "add chain inet {} {} {{ type filter hook output priority 0; policy accept; }}",
        NFT_TABLE, chain
    );
    let r2 = run_exe("nft", &[&chain_spec], 3000).await;
    if !r2.ok {
        return false;
    }
    let _ = run_exe("nft", &["flush", "chain", "inet", NFT_TABLE, chain], 3000).await;
    true
}

async fn flush_nft_chain(chain: &str) {
    let _ = run_exe("nft", &["flush", "chain", "inet", NFT_TABLE, chain], 2500).await;
}

pub fn delete_nft_table_sync() {
    let _ = run_exe_sync("nft", &["delete", "table", "inet", NFT_TABLE]);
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
        flush_nft_chain("webrtc_out").await;
    }
    if remove_dns {
        flush_nft_chain("dns_out").await;
    }
    if remove_ks {
        flush_nft_chain("killswitch_out").await;
    }
    snapshot.created_firewall_rules.retain(|r| !predicate(r));
    if snapshot.created_firewall_rules.is_empty() {
        let _ = run_exe("nft", &["delete", "table", "inet", NFT_TABLE], 2500).await;
    }
}

// ============================================================================
// WebRTC Protection (Linux Browser Managed Policies + nftables STUN block)
// ============================================================================

pub fn is_webrtc_policy_active() -> bool {
    CHROMIUM_POLICY_FILES.iter().any(|p| Path::new(p).exists())
        || std::fs::read_to_string(FIREFOX_POLICY_FILE)
            .map(|c| c.contains(GEOSHIELD_FIREFOX_MARKER))
            .unwrap_or(false)
}

pub fn remove_browser_policy_files_sync() {
    for path in CHROMIUM_POLICY_FILES.iter().chain(CHROMIUM_DOH_POLICY_FILES.iter()) {
        let _ = std::fs::remove_file(path);
    }
    if let Ok(content) = std::fs::read_to_string(FIREFOX_POLICY_FILE) {
        if content.contains(GEOSHIELD_FIREFOX_MARKER) {
            let _ = std::fs::remove_file(FIREFOX_POLICY_FILE);
        }
    }
}

pub fn restore_browser_doh_policies(_snapshot: &SystemStateSnapshot) {
    for path in CHROMIUM_DOH_POLICY_FILES {
        let _ = std::fs::remove_file(path);
    }
}

pub fn is_ecs_free_doh_policy_active() -> bool {
    CHROMIUM_DOH_POLICY_FILES.iter().any(|p| Path::new(p).exists())
}

pub async fn enable_webrtc_protection(
    strict_mode: bool,
    vpn_status: &VpnStatus,
    is_admin: bool,
    snapshot: &mut SystemStateSnapshot,
) -> ActionResult {
    if !is_admin {
        return ActionResult::needs_admin("Run with root privileges (pkexec) for OS-level WebRTC protection.");
    }

    let policy_val = if strict_mode {
        "disable_non_proxied_udp"
    } else {
        "default_public_interface_only"
    };

    let policy_json = format!("{{\n  \"WebRtcIPHandling\": \"{}\"\n}}\n", policy_val);
    for path_str in CHROMIUM_POLICY_FILES {
        let p = Path::new(path_str);
        if let Some(parent) = p.parent() {
            // Create standard Chrome/Chromium/Brave dirs, or write if vendor dir exists
            let always_create = path_str.contains("/chrome/")
                || path_str.contains("/chromium/")
                || path_str.contains("/brave/");
            if always_create || parent.exists() {
                let _ = std::fs::create_dir_all(parent);
                write_file_if_changed(p, &policy_json);
            }
        }
    }

    // Firefox managed policy (never clobber an existing non-GeoShield admin policy)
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

    snapshot
        .created_firewall_rules
        .retain(|r| !r.starts_with("GeoShield_WebRTC_"));

    if ensure_nft_table_and_chain("webrtc_out").await {
        if strict_mode || !vpn_status.connected {
            let r_udp = format!(
                "add rule inet {} webrtc_out udp dport {} drop",
                NFT_TABLE, STUN_PORTS_NFT
            );
            let r_tcp = format!(
                "add rule inet {} webrtc_out tcp dport {} drop",
                NFT_TABLE, STUN_PORTS_NFT
            );
            if run_exe("nft", &[&r_udp], 3000).await.ok {
                snapshot.add_firewall_rule_name("GeoShield_WebRTC_Block_STUN_Global");
            }
            if run_exe("nft", &[&r_tcp], 3000).await.ok {
                snapshot.add_firewall_rule_name("GeoShield_WebRTC_Block_STUN_TCP_Global");
            }
        } else {
            for adapter in &vpn_status.physical_adapters {
                if !is_safe_iface(&adapter.name) {
                    continue;
                }
                let rule = format!(
                    "add rule inet {} webrtc_out oifname \"{}\" udp dport {} drop",
                    NFT_TABLE, adapter.name, STUN_PORTS_NFT
                );
                if run_exe("nft", &[&rule], 3000).await.ok {
                    snapshot.add_firewall_rule_name(&format!(
                        "GeoShield_WebRTC_Block_STUN_{}",
                        adapter.name
                    ));
                }
            }
        }
    }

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
// DNS & IPv6 Leak Protection (nftables on physical interfaces)
// ============================================================================

pub fn is_smart_multihomed_disabled() -> bool {
    // Verify active nftables dns_out chain exists when protection is running
    std::process::Command::new("nft")
        .args(["list", "chain", "inet", NFT_TABLE, "dns_out"])
        .output()
        .map(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains("dport 53"))
        .unwrap_or(false)
}

pub async fn enable_dns_ip_protection(
    block_ipv6_leak: bool,
    vpn_status: &VpnStatus,
    is_admin: bool,
    snapshot: &mut SystemStateSnapshot,
) -> ActionResult {
    if !is_admin {
        return ActionResult::needs_admin("Run with root privileges (pkexec) for DNS & IPv6 protection.");
    }

    // Enforce ECS-free encrypted DoH (Cloudflare IP literals 1.1.1.1 / 1.0.0.1) in Linux Chromium
    // browsers using "automatic" mode (DoH-first with graceful VPN DNS fallback — never hard-bricks!).
    if vpn_status.connected {
        let doh_json = serde_json::json!({
            "BuiltInDnsClientEnabled": true,
            "DnsOverHttpsMode": ECS_FREE_DOH_MODE,
            "DnsOverHttpsTemplates": ECS_FREE_DOH_TEMPLATES
        });
        if let Ok(text) = serde_json::to_string_pretty(&doh_json) {
            for path_str in CHROMIUM_DOH_POLICY_FILES {
                let p = Path::new(path_str);
                if let Some(parent) = p.parent() {
                    let always_create = path_str.contains("/chrome/")
                        || path_str.contains("/chromium/")
                        || path_str.contains("/brave/");
                    if always_create || parent.exists() {
                        let _ = std::fs::create_dir_all(parent);
                        write_file_if_changed(p, &text);
                    }
                }
            }
        }
    } else {
        restore_browser_doh_policies(snapshot);
    }

    snapshot
        .created_firewall_rules
        .retain(|r| !r.starts_with("GeoShield_DNS_") && r != "GeoShield_IPv6_Block_Outbound");

    if ensure_nft_table_and_chain("dns_out").await {
        if vpn_status.connected {
            for adapter in &vpn_status.physical_adapters {
                if !is_safe_iface(&adapter.name) {
                    continue;
                }
                // Exempt uid 0 (root VPN daemons & systemd-resolved) so TUN VPN clients
                // (sing-box, throne, xray, openvpn, wireguard) never starve on DNS TTL expiry!
                let udp_rule = format!(
                    "add rule inet {} dns_out oifname \"{}\" meta skuid != 0 udp dport 53 drop",
                    NFT_TABLE, adapter.name
                );
                let tcp_rule = format!(
                    "add rule inet {} dns_out oifname \"{}\" meta skuid != 0 tcp dport 53 drop",
                    NFT_TABLE, adapter.name
                );
                if run_exe("nft", &[&udp_rule], 3000).await.ok {
                    snapshot.add_firewall_rule_name(&format!("GeoShield_DNS_UDP_{}", adapter.name));
                }
                if run_exe("nft", &[&tcp_rule], 3000).await.ok {
                    snapshot.add_firewall_rule_name(&format!("GeoShield_DNS_TCP_{}", adapter.name));
                }
            }
        }

        if block_ipv6_leak && vpn_status.connected && vpn_status.vpn_ipv6.is_none() {
            let v6_rule = format!(
                "add rule inet {} dns_out ip6 daddr 2000::/3 drop",
                NFT_TABLE
            );
            if run_exe("nft", &[&v6_rule], 3000).await.ok {
                snapshot.add_firewall_rule_name("GeoShield_IPv6_Block_Outbound");
            }
        }
    }

    let _ = run_exe("resolvectl", &["flush-caches"], 2000).await;
    ActionResult::ok("Linux DNS & IPv6 leak protection applied (nftables).")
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
    let _ = run_exe("resolvectl", &["flush-caches"], 2000).await;
}

// ============================================================================
// Wi-Fi-Safe Kill Switch (Atomic nftables chain — NEVER breaks Wi-Fi/DHCP/VPN!)
// ============================================================================

pub async fn heal_stale_firewall_state(is_admin: bool) {
    if !is_admin {
        return;
    }
    let _ = run_exe("nft", &["delete", "table", "inet", NFT_TABLE], 3000).await;
}

pub async fn engage_kill_switch(
    vpn_status: &VpnStatus,
    is_admin: bool,
    snapshot: &mut SystemStateSnapshot,
) -> ActionResult {
    if !is_admin {
        return ActionResult::needs_admin("Root privileges required for Kill Switch.");
    }

    // Lift physical-NIC DNS & IPv6 rules temporarily so VPN clients can ALWAYS resolve & reconnect!
    remove_firewall_rules_matching(snapshot, |r| {
        r.starts_with("GeoShield_KS_")
            || r.starts_with("GeoShield_DNS_")
            || r == "GeoShield_IPv6_Block_Outbound"
    })
    .await;

    let mut applied = 0usize;
    if ensure_nft_table_and_chain("killswitch_out").await {
        for adapter in &vpn_status.physical_adapters {
            if !is_safe_iface(&adapter.name) {
                continue;
            }
            // Block outbound STUN/WebRTC & HTTP/3 QUIC (UDP 443) on physical NICs while preserving
            // LAN, DHCP, DNS 53, and TCP/UDP VPN reconnect tunnels!
            let stun_rule = format!(
                "add rule inet {} killswitch_out oifname \"{}\" udp dport {} drop",
                NFT_TABLE, adapter.name, STUN_PORTS_NFT
            );
            let quic_rule = format!(
                "add rule inet {} killswitch_out oifname \"{}\" udp dport 443 drop",
                NFT_TABLE, adapter.name
            );
            if run_exe("nft", &[&stun_rule], 3000).await.ok {
                snapshot.add_firewall_rule_name(&format!("GeoShield_KS_STUN_{}", adapter.name));
                applied += 1;
            }
            if run_exe("nft", &[&quic_rule], 3000).await.ok {
                snapshot.add_firewall_rule_name(&format!("GeoShield_KS_QUIC_{}", adapter.name));
                applied += 1;
            }
        }
    }

    ActionResult::ok(format!(
        "Linux Kill Switch active ({} nftables rule(s)) — Wi-Fi, DHCP, DNS & VPN reconnect allowed.",
        applied
    ))
}

pub async fn disengage_kill_switch(snapshot: &mut SystemStateSnapshot, is_admin: bool) {
    if !is_admin {
        return;
    }
    flush_nft_chain("killswitch_out").await;
    snapshot
        .created_firewall_rules
        .retain(|r| !r.starts_with("GeoShield_KS_"));
    if snapshot.created_firewall_rules.is_empty() {
        let _ = run_exe("nft", &["delete", "table", "inet", NFT_TABLE], 2500).await;
    }
}

// ============================================================================
// Startup with Linux Desktop (XDG Autostart .desktop)
// ============================================================================

pub fn set_startup_with_windows(enabled: bool) {
    let autostart = std::env::var("GEOSHIELD_USER_CONFIG_HOME")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .or_else(dirs::config_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("autostart")
        .join("geoshield.desktop");

    if enabled {
        if let Some(parent) = autostart.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let exe = std::env::var("APPIMAGE")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| {
                std::env::current_exe()
                    .ok()
                    .map(|p| p.to_string_lossy().to_string())
            })
            .unwrap_or_else(|| "geoshield".to_string());

        let desktop = format!(
            "[Desktop Entry]\nType=Application\nName=GeoShield\nComment=Privacy, Geo-Spoofing & VPN Kill Switch\nExec=\"{}\"\nTerminal=false\nX-GNOME-Autostart-enabled=true\n",
            exe
        );
        let _ = std::fs::write(&autostart, desktop);
    } else {
        let _ = std::fs::remove_file(&autostart);
    }
}

#[cfg(test)]
mod regression_tests {
    use super::*;
    use std::net::Ipv4Addr;

    #[test]
    fn linux_doh_policy_never_bricks_browsers_with_strict_secure_mode_or_hostname_bootstrap() {
        assert_eq!(
            ECS_FREE_DOH_MODE, "automatic",
            "Linux Chromium DoH must use 'automatic' (DoH-first with VPN DNS fallback), NEVER strict 'secure'!"
        );
        assert_eq!(
            FIREFOX_TRR_MODE, 2,
            "Linux Firefox TRR must use mode 2 (TRR-first with fallback), NEVER strict mode 3!"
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
    fn linux_dns_nftables_rule_exempts_root_vpn_daemons() {
        let src = include_str!("protections_linux.rs");
        assert!(
            src.contains("meta skuid != 0 udp dport 53 drop"),
            "Linux DNS nftables rule must exempt uid 0 so TUN VPN daemons never starve!"
        );
    }
}
