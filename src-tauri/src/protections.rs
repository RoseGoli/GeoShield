use crate::models::{ActionResult, ActiveLocationTarget, SystemStateSnapshot, VpnStatus};
use crate::win_utils::{
    delete_registry_value, query_registry_value, restore_registry_entry, run_exe,
    set_registry_dword, set_registry_sz,
};
use futures_util::future::join_all;
use std::net::Ipv4Addr;
use std::path::PathBuf;

// Registry paths
const GEO_NATION_KEY: &str = "HKCU\\Control Panel\\International\\Geo";
const INTL_KEY: &str = "HKCU\\Control Panel\\International";
const LOCATION_CONSENT_HKLM: &str =
    "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\location";
const LOCATION_CONSENT_HKCU: &str =
    "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\location";
const LOCATION_CONSENT_NONPACKAGED_HKLM: &str =
    "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\location\\NonPackaged";
const LOCATION_CONSENT_NONPACKAGED_HKCU: &str =
    "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\CapabilityAccessManager\\ConsentStore\\location\\NonPackaged";
const DEVICE_ACCESS_LOCATION_HKCU: &str =
    "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\DeviceAccess\\Global\\{BFA794E4-F964-4FDB-90F6-51056BFE4B44}";
const LOCATION_SENSORS_POLICY_HKLM: &str =
    "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows\\LocationAndSensors";
const GEOSHIELD_LOCATION_HKCU: &str = "HKCU\\Software\\GeoShield\\ActiveLocation";
const CHROMIUM_POLICY_KEYS: &[&str] = &[
    "HKLM\\SOFTWARE\\Policies\\Google\\Chrome",
    "HKLM\\SOFTWARE\\Policies\\Microsoft\\Edge",
    "HKLM\\SOFTWARE\\Policies\\BraveSoftware\\Brave",
    "HKLM\\SOFTWARE\\Policies\\Vivaldi",
    "HKLM\\SOFTWARE\\Policies\\Opera Software",
];
const FIREFOX_PREF_KEY: &str = "HKLM\\SOFTWARE\\Policies\\Mozilla\\Firefox\\Preferences";
const DNS_CLIENT_POLICY_KEY: &str = "HKLM\\SOFTWARE\\Policies\\Microsoft\\Windows NT\\DNSClient";
const STARTUP_RUN_KEY: &str = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Run";
pub const ECS_FREE_DOH_MODE: &str = "automatic";
pub const ECS_FREE_DOH_TEMPLATES: &str =
    "https://1.1.1.1/dns-query{?dns} https://1.0.0.1/dns-query{?dns}";
pub const FIREFOX_TRR_MODE: u32 = 2; // TRR-first with graceful VPN DNS fallback (NEVER mode 3!)
pub const FIREFOX_DOH_URI: &str = "https://mozilla.cloudflare-dns.com/dns-query";

/// Writes a REG_SZ only when the existing value differs so Chrome/Edge/Brave do NOT fire
/// `RegNotifyChangeKeyValue` and flush active network sockets on unchanged periodic syncs.
fn set_registry_sz_if_changed(key: &str, name: &str, val: &str) {
    let cur = query_registry_value(key, name);
    if cur.existed && cur.value_data.as_deref() == Some(val) {
        return;
    }
    set_registry_sz(key, name, val);
}

fn set_registry_dword_if_changed(key: &str, name: &str, val: u32) {
    let cur = query_registry_value(key, name);
    let expected = val.to_string();
    if cur.existed && cur.value_data.as_deref() == Some(expected.as_str()) {
        return;
    }
    set_registry_dword(key, name, val);
}

const STUN_UDP_PORTS: &str = "3478,3479,5349,19302-19309";
const WEBRTC_RULE_PREFIX: &str = "GeoShield_WebRTC_";
const DNS_RULE_PREFIX: &str = "GeoShield_DNS_";
const IPV6_RULE_NAME: &str = "GeoShield_IPv6_Block_Outbound";
const KS_RULE_PREFIX: &str = "GeoShield_KS_";
const PUBLIC_IPV4_RANGES: &str =
    "1.0.0.0-9.255.255.255,11.0.0.0-126.255.255.255,128.0.0.0-169.253.255.255,169.255.0.0-172.15.255.255,172.32.0.0-192.167.255.255,192.169.0.0-223.255.255.255";

// ============================================================================
// Timezone, GeoID & Locale (Native Registry + tzutil.exe)
// ============================================================================

pub async fn get_current_windows_timezone() -> String {
    crate::timezone::get_current_windows_timezone().await
}

pub fn get_current_geo_id() -> Option<i32> {
    let entry = query_registry_value(GEO_NATION_KEY, "Nation");
    entry.value_data.and_then(|s| s.trim().parse::<i32>().ok())
}

pub fn get_current_locale() -> Option<String> {
    let entry = query_registry_value(INTL_KEY, "LocaleName");
    entry.value_data.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub async fn apply_timezone(
    target_win_tz: &str,
    utc_offset_hint: Option<&str>,
    is_admin: bool,
    snapshot: &mut SystemStateSnapshot,
) -> (ActionResult, Option<String>) {
    let current = get_current_windows_timezone().await;
    if snapshot.original_windows_timezone.is_none() && current != "Unknown" {
        snapshot.original_windows_timezone = Some(current.clone());
    }
    let resolved_preferred =
        crate::timezone::resolve_best_installed_timezone(target_win_tz, utc_offset_hint);
    if current.eq_ignore_ascii_case(&resolved_preferred)
        || current.eq_ignore_ascii_case(target_win_tz)
    {
        return (
            ActionResult::ok(format!("Timezone already {}.", current)),
            Some(current),
        );
    }
    // Always attempt timezone update (Windows 10/11 often grants SeTimeZonePrivilege even to standard users).
    // Only report requiresAdmin if setting actually fails while non-admin.
    match crate::timezone::set_system_timezone_reliable(target_win_tz, utc_offset_hint).await {
        Ok(applied) => (
            ActionResult::ok(format!("Timezone changed: \"{}\" -> \"{}\".", current, applied)),
            Some(applied),
        ),
        Err(_err) if !is_admin => (
            ActionResult::needs_admin(
                "Administrator privileges required to change Windows timezone.",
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
    if snapshot.original_geo_id.is_none() {
        snapshot.original_geo_id = get_current_geo_id();
    }
    if snapshot.original_locale.is_none() {
        snapshot.original_locale = get_current_locale();
    }
    // Back up Geo\Name so restore/recovery ALWAYS reverts both Nation and ISO Name!
    snapshot.add_registry_backup_once(query_registry_value(GEO_NATION_KEY, "Name"));

    if target.windows_geo_id > 0 {
        set_registry_sz(GEO_NATION_KEY, "Nation", &target.windows_geo_id.to_string());
        set_registry_sz(GEO_NATION_KEY, "Name", &target.country_code.to_uppercase());
    }

    if sync_locale
        && target.locale.contains('-')
        && target.locale.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    {
        set_registry_sz(INTL_KEY, "LocaleName", &target.locale);
    }

    crate::win_utils::broadcast_intl_change();
    ActionResult::ok(format!("Region updated to {}.", target.country))
}

pub async fn restore_timezone_and_locale(snapshot: &SystemStateSnapshot, is_admin: bool) {
    if let Some(geo_id) = snapshot.original_geo_id {
        set_registry_sz(GEO_NATION_KEY, "Nation", &geo_id.to_string());
    }
    for entry in &snapshot.registry_backups {
        if entry.key_path.eq_ignore_ascii_case(GEO_NATION_KEY)
            && entry.value_name.eq_ignore_ascii_case("Name")
        {
            restore_registry_entry(entry);
        }
    }
    if let Some(ref loc) = snapshot.original_locale {
        set_registry_sz(INTL_KEY, "LocaleName", loc);
    }
    if is_admin {
        if let Some(ref orig_tz) = snapshot.original_windows_timezone {
            let current = get_current_windows_timezone().await;
            if !current.eq_ignore_ascii_case(orig_tz) {
                let _ = crate::timezone::set_system_timezone_reliable(orig_tz, None).await;
            }
        }
    }
    crate::win_utils::broadcast_intl_change();
}

// ============================================================================
// Location Spoofing (Full Windows Sensor & Consent Lockdown — < 2 ms!)
// ============================================================================

pub fn enable_location_spoof(
    target: &ActiveLocationTarget,
    is_admin: bool,
    snapshot: &mut SystemStateSnapshot,
) -> ActionResult {
    // 1. User-level location consent (Packaged UWP + NonPackaged Win32 browsers + legacy DeviceAccess)
    for (key, val_name) in [
        (LOCATION_CONSENT_HKCU, "Value"),
        (LOCATION_CONSENT_NONPACKAGED_HKCU, "Value"),
        (DEVICE_ACCESS_LOCATION_HKCU, "Value"),
    ] {
        snapshot.add_registry_backup_once(query_registry_value(key, val_name));
        set_registry_sz(key, val_name, "Deny");
    }

    // 2. Machine-level location consent + Enterprise Windows LocationAndSensors policy + Firefox OS geo
    if is_admin {
        for (key, val_name) in [
            (LOCATION_CONSENT_HKLM, "Value"),
            (LOCATION_CONSENT_NONPACKAGED_HKLM, "Value"),
        ] {
            snapshot.add_registry_backup_once(query_registry_value(key, val_name));
            set_registry_sz(key, val_name, "Deny");
        }
        for policy_name in [
            "DisableLocation",
            "DisableWindowsLocationProvider",
            "DisableLocationScripting",
        ] {
            snapshot.add_registry_backup_once(query_registry_value(
                LOCATION_SENSORS_POLICY_HKLM,
                policy_name,
            ));
            set_registry_dword(LOCATION_SENSORS_POLICY_HKLM, policy_name, 1);
        }
        // Prevent Firefox from falling back to Windows Wi-Fi/GPS location provider
        snapshot.add_registry_backup_once(query_registry_value(
            FIREFOX_PREF_KEY,
            "geo.provider.ms-windows-location",
        ));
        set_registry_dword(FIREFOX_PREF_KEY, "geo.provider.ms-windows-location", 0);
    }

    // 3. Publish active target metadata for diagnostics / local tools
    set_registry_sz(GEOSHIELD_LOCATION_HKCU, "City", &target.city);
    set_registry_sz(GEOSHIELD_LOCATION_HKCU, "Country", &target.country);
    set_registry_sz(GEOSHIELD_LOCATION_HKCU, "CountryCode", &target.country_code);
    set_registry_sz(GEOSHIELD_LOCATION_HKCU, "Latitude", &target.latitude.to_string());
    set_registry_sz(GEOSHIELD_LOCATION_HKCU, "Longitude", &target.longitude.to_string());
    set_registry_sz(GEOSHIELD_LOCATION_HKCU, "Timezone", &target.iana_timezone);
    set_registry_sz(GEOSHIELD_LOCATION_HKCU, "Locale", &target.locale);

    ActionResult::ok(format!("Location spoofed to {}, {}.", target.city, target.country_code))
}

pub fn restore_location_spoof(snapshot: &SystemStateSnapshot, is_admin: bool) {
    for entry in &snapshot.registry_backups {
        let is_user_loc = entry.key_path.eq_ignore_ascii_case(LOCATION_CONSENT_HKCU)
            || entry.key_path.eq_ignore_ascii_case(LOCATION_CONSENT_NONPACKAGED_HKCU)
            || entry.key_path.eq_ignore_ascii_case(DEVICE_ACCESS_LOCATION_HKCU);
        let is_admin_loc = is_admin
            && (entry.key_path.eq_ignore_ascii_case(LOCATION_CONSENT_HKLM)
                || entry.key_path.eq_ignore_ascii_case(LOCATION_CONSENT_NONPACKAGED_HKLM)
                || entry.key_path.eq_ignore_ascii_case(LOCATION_SENSORS_POLICY_HKLM)
                || (entry.key_path.eq_ignore_ascii_case(FIREFOX_PREF_KEY)
                    && entry
                        .value_name
                        .eq_ignore_ascii_case("geo.provider.ms-windows-location")));
        if is_user_loc || is_admin_loc {
            restore_registry_entry(entry);
        }
    }
}

// ============================================================================
// WebRTC Protection (Native Registry + parallel netsh.exe)
// ============================================================================

pub fn is_webrtc_policy_active() -> bool {
    query_registry_value(CHROMIUM_POLICY_KEYS[0], "WebRtcIPHandling").existed
        || query_registry_value(CHROMIUM_POLICY_KEYS[1], "WebRtcIPHandling").existed
}

pub async fn remove_firewall_rules_matching(
    snapshot: &mut SystemStateSnapshot,
    predicate: impl Fn(&str) -> bool,
) {
    let to_remove: Vec<String> = snapshot
        .created_firewall_rules
        .iter()
        .filter(|r| predicate(r))
        .cloned()
        .collect();

    if !to_remove.is_empty() {
        let futs = to_remove.iter().map(|name| {
            let arg = format!("name={}", name);
            async move {
                let _ = run_exe(
                    "netsh.exe",
                    &["advfirewall", "firewall", "delete", "rule", &arg],
                    4000,
                )
                .await;
            }
        });
        join_all(futs).await;
    }

    snapshot.created_firewall_rules.retain(|r| !predicate(r));
}

pub async fn enable_webrtc_protection(
    strict_mode: bool,
    vpn_status: &VpnStatus,
    is_admin: bool,
    snapshot: &mut SystemStateSnapshot,
) -> ActionResult {
    if !is_admin {
        return ActionResult::needs_admin("Run as Administrator to enable OS-level WebRTC protection.");
    }

    let policy_val = if strict_mode {
        "disable_non_proxied_udp"
    } else {
        "default_public_interface_only"
    };

    for key in CHROMIUM_POLICY_KEYS {
        let backup = query_registry_value(key, "WebRtcIPHandling");
        snapshot.add_registry_backup_once(backup);
        set_registry_sz_if_changed(key, "WebRtcIPHandling", policy_val);
    }

    let mut firefox_prefs: Vec<&str> = vec![
        "media.peerconnection.ice.default_address_only",
        "media.peerconnection.ice.no_host",
    ];
    if strict_mode {
        firefox_prefs.push("media.peerconnection.ice.proxy_only_if_behind_proxy");
    }
    for pref in firefox_prefs {
        let backup = query_registry_value(FIREFOX_PREF_KEY, pref);
        snapshot.add_registry_backup_once(backup);
        set_registry_dword_if_changed(FIREFOX_PREF_KEY, pref, 1);
    }

    remove_firewall_rules_matching(snapshot, |r| r.starts_with(WEBRTC_RULE_PREFIX)).await;

    if strict_mode || !vpn_status.connected {
        let mut strict_rules: Vec<(String, &'static str)> = vec![
            (format!("{}Block_STUN_Global", WEBRTC_RULE_PREFIX), "UDP"),
            (format!("{}Block_STUN_TCP_Global", WEBRTC_RULE_PREFIX), "TCP"),
        ];
        let futs = strict_rules.drain(..).map(|(rule_name, proto)| async move {
            let name_arg = format!("name={}", rule_name);
            let proto_arg = format!("protocol={}", proto);
            let port_arg = format!("remoteport={}", STUN_UDP_PORTS);
            let res = run_exe(
                "netsh.exe",
                &[
                    "advfirewall",
                    "firewall",
                    "add",
                    "rule",
                    &name_arg,
                    "dir=out",
                    "action=block",
                    &proto_arg,
                    &port_arg,
                    "profile=any",
                    "enable=yes",
                ],
                4000,
            )
            .await;
            if res.ok {
                Some(rule_name)
            } else {
                None
            }
        });
        for added in join_all(futs).await.into_iter().flatten() {
            snapshot.add_firewall_rule_name(&added);
        }
    } else {
        let mut specs: Vec<(String, String)> = Vec::new();
        for adapter in &vpn_status.physical_adapters {
            for ip in &adapter.ipv4_addresses {
                if ip.parse::<Ipv4Addr>().is_ok() {
                    let rule_name =
                        format!("{}Block_STUN_Physical_{}", WEBRTC_RULE_PREFIX, ip.replace('.', "_"));
                    specs.push((rule_name, ip.clone()));
                }
            }
        }
        let futs = specs.into_iter().map(|(rule_name, ip)| async move {
            let name_arg = format!("name={}", rule_name);
            let local_arg = format!("localip={}", ip);
            let port_arg = format!("remoteport={}", STUN_UDP_PORTS);
            let res = run_exe(
                "netsh.exe",
                &[
                    "advfirewall",
                    "firewall",
                    "add",
                    "rule",
                    &name_arg,
                    "dir=out",
                    "action=block",
                    "protocol=UDP",
                    &local_arg,
                    &port_arg,
                    "profile=any",
                    "enable=yes",
                ],
                4000,
            )
            .await;
            if res.ok {
                Some(rule_name)
            } else {
                None
            }
        });
        for added in join_all(futs).await.into_iter().flatten() {
            snapshot.add_firewall_rule_name(&added);
        }
    }

    ActionResult::ok(format!("WebRTC protection enabled ({}).", policy_val))
}

/// Wildcard-sweeps any Windows Firewall rules matching `<prefix>*` (even orphaned ones that
/// drifted out of `snapshot.created_firewall_rules`). NEVER touches non-GeoShield rules or
/// `DefaultOutboundAction`.
pub async fn sweep_firewall_rules_by_prefix(prefix: &str) {
    if !prefix.starts_with("GeoShield_")
        || !prefix
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return;
    }
    let cmd = format!(
        "$ErrorActionPreference='SilentlyContinue'; Remove-NetFirewallRule -DisplayName '{}*' -ErrorAction SilentlyContinue",
        prefix
    );
    let _ = run_exe(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &cmd,
        ],
        6000,
    )
    .await;
}

pub async fn disable_and_restore_webrtc(snapshot: &mut SystemStateSnapshot, is_admin: bool) {
    if !is_admin {
        return;
    }
    for entry in &snapshot.registry_backups {
        let is_target = CHROMIUM_POLICY_KEYS
            .iter()
            .any(|k| entry.key_path.eq_ignore_ascii_case(k))
            || (entry.key_path.eq_ignore_ascii_case(FIREFOX_PREF_KEY)
                && entry.value_name.starts_with("media.peerconnection."));
        if is_target {
            restore_registry_entry(entry);
        }
    }
    remove_firewall_rules_matching(snapshot, |r| r.starts_with(WEBRTC_RULE_PREFIX)).await;
    sweep_firewall_rules_by_prefix(WEBRTC_RULE_PREFIX).await;
}

// ============================================================================
// DNS & IPv6 Leak Protection
// ============================================================================

pub fn is_smart_multihomed_disabled() -> bool {
    let e = query_registry_value(DNS_CLIENT_POLICY_KEY, "DisableSmartNameResolution");
    e.existed && e.value_data.as_deref() == Some("1")
}

pub fn is_ecs_free_doh_policy_active() -> bool {
    CHROMIUM_POLICY_KEYS.iter().any(|k| {
        let mode = query_registry_value(k, "DnsOverHttpsMode");
        let tpl = query_registry_value(k, "DnsOverHttpsTemplates");
        let mode_ok = matches!(mode.value_data.as_deref(), Some("automatic" | "secure"));
        let tpl_ok = tpl
            .value_data
            .as_deref()
            .map(|s| s.contains("1.1.1.1") || s.contains("cloudflare-dns.com"))
            .unwrap_or(false);
        mode.existed && mode_ok && tpl.existed && tpl_ok
    })
}

pub async fn enable_dns_ip_protection(
    block_ipv6_leak: bool,
    vpn_status: &VpnStatus,
    is_admin: bool,
    snapshot: &mut SystemStateSnapshot,
) -> ActionResult {
    if !is_admin {
        return ActionResult::needs_admin("Run as Administrator to enable OS-level DNS & IPv6 protection.");
    }

    let backup = query_registry_value(DNS_CLIENT_POLICY_KEY, "DisableSmartNameResolution");
    snapshot.add_registry_backup_once(backup);
    set_registry_dword_if_changed(DNS_CLIENT_POLICY_KEY, "DisableSmartNameResolution", 1);

    // Enable Windows 11 automatic DoH upgrade when available
    let doh_os_backup = query_registry_value(DNS_CLIENT_POLICY_KEY, "EnableAutoDoh");
    snapshot.add_registry_backup_once(doh_os_backup);
    set_registry_dword_if_changed(DNS_CLIENT_POLICY_KEY, "EnableAutoDoh", 2);

    // Enforce ECS-free encrypted DNS-over-HTTPS (Cloudflare IP literals 1.1.1.1 / 1.0.0.1) in
    // Chrome, Edge, Brave, Vivaldi, Opera, and Firefox while VPN is connected!
    // Uses "automatic" mode + IP-literal templates (zero DNS bootstrap deadlock, zero hard-fail
    // browser internet cutoffs if a VPN proxy briefly resets TLS, and zero ECS subnet leaks!).
    if vpn_status.connected {
        for key in CHROMIUM_POLICY_KEYS {
            snapshot.add_registry_backup_once(query_registry_value(key, "BuiltInDnsClientEnabled"));
            snapshot.add_registry_backup_once(query_registry_value(key, "DnsOverHttpsMode"));
            snapshot.add_registry_backup_once(query_registry_value(key, "DnsOverHttpsTemplates"));
            set_registry_dword_if_changed(key, "BuiltInDnsClientEnabled", 1);
            set_registry_sz_if_changed(key, "DnsOverHttpsMode", ECS_FREE_DOH_MODE);
            set_registry_sz_if_changed(key, "DnsOverHttpsTemplates", ECS_FREE_DOH_TEMPLATES);
        }
        snapshot.add_registry_backup_once(query_registry_value(FIREFOX_PREF_KEY, "network.trr.mode"));
        snapshot.add_registry_backup_once(query_registry_value(FIREFOX_PREF_KEY, "network.trr.uri"));
        snapshot.add_registry_backup_once(query_registry_value(
            FIREFOX_PREF_KEY,
            "network.trr.bootstrapAddr",
        ));
        set_registry_dword_if_changed(FIREFOX_PREF_KEY, "network.trr.mode", FIREFOX_TRR_MODE);
        set_registry_sz_if_changed(FIREFOX_PREF_KEY, "network.trr.uri", FIREFOX_DOH_URI);
        set_registry_sz_if_changed(FIREFOX_PREF_KEY, "network.trr.bootstrapAddr", "1.1.1.1");
    } else {
        restore_browser_doh_policies(snapshot);
    }

    remove_firewall_rules_matching(snapshot, |r| {
        r.starts_with(DNS_RULE_PREFIX) || r == IPV6_RULE_NAME
    })
    .await;
    // Also sweep any stale physical-IP DNS rules left behind after Wi-Fi DHCP IP renewal!
    sweep_firewall_rules_by_prefix(DNS_RULE_PREFIX).await;

    let mut rules: Vec<(String, Vec<String>)> = Vec::new();
    // Scope physical-NIC port 53 blocking strictly to web browsers (NOT blanket system-wide!)
    // so VPN/TUN clients (throne-tun, sing-box, v2ray, xray, clash, wireguard, openvpn) and
    // desktop apps like Telegram NEVER starve when their bootstrap/direct DNS cache TTL expires!
    // OS-level DNS leaks are already stopped by `DisableSmartNameResolution = 1` above.
    if vpn_status.connected {
        let browsers = discover_installed_browsers();
        let phys_ips: Vec<String> = vpn_status
            .physical_adapters
            .iter()
            .flat_map(|a| a.ipv4_addresses.iter())
            .filter(|ip| ip.parse::<Ipv4Addr>().is_ok())
            .cloned()
            .collect();
        if !phys_ips.is_empty() {
            let local_ip_list = phys_ips.join(",");
            for (idx, exe_path) in browsers.iter().enumerate() {
                for proto in ["UDP", "TCP"] {
                    let rule_name =
                        format!("{}Block_Browser_{}_{}", DNS_RULE_PREFIX, proto, idx + 1);
                    rules.push((
                        rule_name.clone(),
                        vec![
                            "advfirewall".into(),
                            "firewall".into(),
                            "add".into(),
                            "rule".into(),
                            format!("name={}", rule_name),
                            "dir=out".into(),
                            "action=block".into(),
                            format!("program={}", exe_path),
                            format!("protocol={}", proto),
                            format!("localip={}", local_ip_list),
                            "remoteport=53".into(),
                            "profile=any".into(),
                            "enable=yes".into(),
                        ],
                    ));
                }
            }
        }
    }

    // Only block global IPv6 when actively connected to an IPv4-only VPN (never when VPN is down!)
    if block_ipv6_leak && vpn_status.connected && vpn_status.vpn_ipv6.is_none() {
        rules.push((
            IPV6_RULE_NAME.to_string(),
            vec![
                "advfirewall".into(),
                "firewall".into(),
                "add".into(),
                "rule".into(),
                format!("name={}", IPV6_RULE_NAME),
                "dir=out".into(),
                "action=block".into(),
                "protocol=any".into(),
                "remoteip=2000::/3".into(),
                "profile=any".into(),
                "enable=yes".into(),
            ],
        ));
    }

    let futs = rules.into_iter().map(|(rule_name, args)| async move {
        let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        let res = run_exe("netsh.exe", &arg_refs, 4000).await;
        if res.ok {
            Some(rule_name)
        } else {
            None
        }
    });

    let (added_rules, _) = tokio::join!(join_all(futs), run_exe("ipconfig.exe", &["/flushdns"], 3000));
    for r in added_rules.into_iter().flatten() {
        snapshot.add_firewall_rule_name(&r);
    }

    ActionResult::ok("DNS & IPv6 leak protection applied.")
}

pub fn restore_browser_doh_policies(snapshot: &SystemStateSnapshot) {
    for entry in &snapshot.registry_backups {
        let is_chromium_doh = CHROMIUM_POLICY_KEYS
            .iter()
            .any(|k| entry.key_path.eq_ignore_ascii_case(k))
            && (entry.value_name.eq_ignore_ascii_case("BuiltInDnsClientEnabled")
                || entry.value_name.eq_ignore_ascii_case("DnsOverHttpsMode")
                || entry.value_name.eq_ignore_ascii_case("DnsOverHttpsTemplates"));
        let is_ff_doh = entry.key_path.eq_ignore_ascii_case(FIREFOX_PREF_KEY)
            && entry.value_name.starts_with("network.trr.");
        if is_chromium_doh || is_ff_doh {
            restore_registry_entry(entry);
        }
    }
}

pub async fn disable_and_restore_dns_ip(snapshot: &mut SystemStateSnapshot, is_admin: bool) {
    if !is_admin {
        return;
    }
    for entry in &snapshot.registry_backups {
        if entry.key_path.eq_ignore_ascii_case(DNS_CLIENT_POLICY_KEY) {
            restore_registry_entry(entry);
        }
    }
    restore_browser_doh_policies(snapshot);
    tokio::join!(
        async {
            remove_firewall_rules_matching(snapshot, |r| {
                r.starts_with(DNS_RULE_PREFIX) || r == IPV6_RULE_NAME
            })
            .await;
            sweep_firewall_rules_by_prefix(DNS_RULE_PREFIX).await;
            sweep_firewall_rules_by_prefix("GeoShield_IPv6_").await;
        },
        run_exe("ipconfig.exe", &["/flushdns"], 3000)
    );
}

// ============================================================================
// Wi-Fi-Safe Kill Switch (NEVER modifies DefaultOutboundAction!)
// ============================================================================

fn discover_installed_browsers() -> Vec<String> {
    let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
    let pf = std::env::var("ProgramFiles").unwrap_or_else(|_| "C:\\Program Files".to_string());
    let pf86 =
        std::env::var("ProgramFiles(x86)").unwrap_or_else(|_| "C:\\Program Files (x86)".to_string());

    let candidates = [
        PathBuf::from(&pf).join("Google\\Chrome\\Application\\chrome.exe"),
        PathBuf::from(&pf86).join("Google\\Chrome\\Application\\chrome.exe"),
        PathBuf::from(&local).join("Google\\Chrome\\Application\\chrome.exe"),
        PathBuf::from(&pf).join("Microsoft\\Edge\\Application\\msedge.exe"),
        PathBuf::from(&pf86).join("Microsoft\\Edge\\Application\\msedge.exe"),
        PathBuf::from(&pf).join("BraveSoftware\\Brave-Browser\\Application\\brave.exe"),
        PathBuf::from(&local).join("BraveSoftware\\Brave-Browser\\Application\\brave.exe"),
        PathBuf::from(&pf).join("Mozilla Firefox\\firefox.exe"),
        PathBuf::from(&pf86).join("Mozilla Firefox\\firefox.exe"),
        PathBuf::from(&local).join("Programs\\Opera\\opera.exe"),
        PathBuf::from(&local).join("Programs\\Opera GX\\opera.exe"),
        PathBuf::from(&local).join("Vivaldi\\Application\\vivaldi.exe"),
        PathBuf::from(&pf).join("Vivaldi\\Application\\vivaldi.exe"),
        PathBuf::from(&local).join("Chromium\\Application\\chrome.exe"),
        PathBuf::from(&pf).join("LibreWolf\\librewolf.exe"),
        PathBuf::from(&pf).join("Waterfox\\waterfox.exe"),
    ];

    candidates
        .into_iter()
        .filter(|p| p.exists())
        .map(|p| p.to_string_lossy().to_string())
        .collect()
}

/// Only called if a leftover snapshot indicates an unclean previous shutdown.
pub async fn heal_stale_firewall_state(is_admin: bool) {
    if !is_admin {
        return;
    }
    let _ = run_exe(
        "powershell.exe",
        &[
            "-NoProfile",
            "-NonInteractive",
            "-WindowStyle",
            "Hidden",
            "-Command",
            "$ErrorActionPreference='SilentlyContinue'; Get-NetFirewallRule -DisplayName 'GeoShield_KS_*' | Remove-NetFirewallRule; Set-NetFirewallProfile -Profile Domain,Private,Public -DefaultOutboundAction Allow",
        ],
        8000,
    )
    .await;
}

pub async fn engage_kill_switch(
    vpn_status: &VpnStatus,
    is_admin: bool,
    snapshot: &mut SystemStateSnapshot,
) -> ActionResult {
    if !is_admin {
        return ActionResult::needs_admin("Administrator privileges required for Kill Switch.");
    }

    // 1. Clear stale KS rules AND temporarily release physical-NIC DNS port-53 & global IPv6 rules
    //    so VPN clients (V2Ray/Xray/WireGuard/OpenVPN/Proton/Clash/etc.) can ALWAYS resolve their
    //    VPN server hostname and reconnect over IPv4 or IPv6! DNS/IPv6 shields are automatically
    //    re-armed the moment the VPN tunnel comes back up.
    remove_firewall_rules_matching(snapshot, |r| {
        r.starts_with(KS_RULE_PREFIX)
            || r.starts_with(DNS_RULE_PREFIX)
            || r == IPV6_RULE_NAME
    })
    .await;
    tokio::join!(
        sweep_firewall_rules_by_prefix(KS_RULE_PREFIX),
        sweep_firewall_rules_by_prefix(DNS_RULE_PREFIX),
        sweep_firewall_rules_by_prefix("GeoShield_IPv6_"),
    );

    let browsers = discover_installed_browsers();
    let mut rules: Vec<(String, Vec<String>)> = Vec::new();

    // 2. Block all installed web browsers on ALL public IPv4 & IPv6 addresses (all ports)
    //    so browsing cannot leak your real ISP IP while the VPN is down.
    for (idx, exe_path) in browsers.iter().enumerate() {
        let rule_name = format!("{}Block_Browser_{}", KS_RULE_PREFIX, idx + 1);
        rules.push((
            rule_name.clone(),
            vec![
                "advfirewall".into(),
                "firewall".into(),
                "add".into(),
                "rule".into(),
                format!("name={}", rule_name),
                "dir=out".into(),
                "action=block".into(),
                format!("program={}", exe_path),
                format!("remoteip={},2000::/3", PUBLIC_IPV4_RANGES),
                "profile=any".into(),
                "enable=yes".into(),
            ],
        ));
    }

    // 3. Block outbound STUN/WebRTC UDP on physical NICs without blocking TCP 80/8080/443 or DNS 53,
    //    guaranteeing V2Ray/Xray/Clash/Cloudflare-CDN (ports 80/443/8080) & all VPN protocols can reconnect!
    for adapter in &vpn_status.physical_adapters {
        for ip in &adapter.ipv4_addresses {
            if ip.parse::<Ipv4Addr>().is_err() {
                continue;
            }
            let safe_ip = ip.replace('.', "_");
            let rule_name = format!("{}Block_STUN_{}", KS_RULE_PREFIX, safe_ip);
            rules.push((
                rule_name.clone(),
                vec![
                    "advfirewall".into(),
                    "firewall".into(),
                    "add".into(),
                    "rule".into(),
                    format!("name={}", rule_name),
                    "dir=out".into(),
                    "action=block".into(),
                    "protocol=UDP".into(),
                    format!("localip={}", ip),
                    format!("remoteip={}", PUBLIC_IPV4_RANGES),
                    format!("remoteport={}", STUN_UDP_PORTS),
                    "profile=any".into(),
                    "enable=yes".into(),
                ],
            ));
        }
    }

    let futs = rules.into_iter().map(|(rule_name, args)| async move {
        let arg_refs: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
        let res = run_exe("netsh.exe", &arg_refs, 4000).await;
        if res.ok {
            Some(rule_name)
        } else {
            None
        }
    });

    for added in join_all(futs).await.into_iter().flatten() {
        snapshot.add_firewall_rule_name(&added);
    }

    ActionResult::ok(format!(
        "Kill Switch active — blocked {} browser(s) & WebRTC STUN while allowing Wi-Fi, DNS & VPN reconnect.",
        browsers.len()
    ))
}

pub async fn disengage_kill_switch(snapshot: &mut SystemStateSnapshot, is_admin: bool) {
    if !is_admin {
        return;
    }
    // Always remove tracked KS rules AND wildcard-sweep Windows Firewall for any orphaned
    // GeoShield_KS_* browser block rules, then flush DNS so browsers & apps reconnect immediately!
    remove_firewall_rules_matching(snapshot, |r| r.starts_with(KS_RULE_PREFIX)).await;
    tokio::join!(
        sweep_firewall_rules_by_prefix(KS_RULE_PREFIX),
        run_exe("ipconfig.exe", &["/flushdns"], 3000),
    );
}

// ============================================================================
// Startup with Windows (HKCU\Software\Microsoft\Windows\CurrentVersion\Run)
// ============================================================================

pub fn set_startup_with_windows(enabled: bool) {
    if enabled {
        if let Ok(exe) = std::env::current_exe() {
            let cmd = format!("\"{}\"", exe.to_string_lossy());
            set_registry_sz(STARTUP_RUN_KEY, "GeoShield", &cmd);
        }
    } else {
        delete_registry_value(STARTUP_RUN_KEY, "GeoShield");
    }
}

#[cfg(test)]
mod regression_tests {
    use super::*;

    #[test]
    fn doh_policy_never_bricks_browsers_with_strict_secure_mode_or_hostname_bootstrap() {
        // Regression guard: DnsOverHttpsMode="secure" + hostname templates caused hard
        // ERR_NAME_NOT_RESOLVED browser cutoffs whenever a VPN proxy hiccuped or port 53 was blocked.
        assert_eq!(
            ECS_FREE_DOH_MODE, "automatic",
            "Chromium DoH must use 'automatic' (DoH-first with VPN DNS fallback), NEVER strict 'secure'!"
        );
        assert_eq!(
            FIREFOX_TRR_MODE, 2,
            "Firefox TRR must use mode 2 (TRR-first with fallback), NEVER strict mode 3!"
        );
        let templates: Vec<&str> = ECS_FREE_DOH_TEMPLATES.split_whitespace().collect();
        assert!(!templates.is_empty(), "DoH templates cannot be empty");
        for tpl in templates {
            assert!(
                tpl.starts_with("https://") && tpl.ends_with("/dns-query{?dns}"),
                "DoH template must be valid RFC 8484 GET template: {}",
                tpl
            );
            let host = tpl
                .trim_start_matches("https://")
                .split('/')
                .next()
                .unwrap_or("");
            assert!(
                host.parse::<Ipv4Addr>().is_ok(),
                "DoH template host '{}' must be an IPv4 literal (zero DNS bootstrap deadlock)!",
                host
            );
        }
    }

    #[test]
    fn windows_firewall_never_uses_global_default_outbound_block() {
        // Regression guard: NEVER lock out Wi-Fi / DHCP / VPN reconnects via global firewall block.
        let src = include_str!("protections.rs");
        let forbidden = concat!("-DefaultOutboundAction ", "Block");
        assert!(
            !src.contains(forbidden),
            "protections.rs must NEVER set {}!",
            forbidden
        );
        // Also guarantee physical-NIC port-53 rules stay strictly browser-scoped (`program=`),
        // so TUN VPN clients (v2RayTun, throne-tun, sing-box, xray, clash) & Telegram never starve!
        assert!(
            src.contains("format!(\"program={}\", exe_path)"),
            "DNS port-53 physical-NIC rules must remain browser-scoped!"
        );
    }
}
