use crate::models::{NetworkAdapterSummary, VpnStatus};
use crate::win_utils::run_exe;

const VPN_KEYWORDS: &[&str] = &[
    "wireguard",
    "wintun",
    "openvpn",
    "tap-windows",
    "tap-nordvpn",
    "nordlynx",
    "nordvpn",
    "protonvpn",
    "proton",
    "mullvad",
    "expressvpn",
    "surfshark",
    "cyberghost",
    "ivpn",
    "tailscale",
    "zerotier",
    "anyconnect",
    "cisco",
    "fortinet",
    "fortissl",
    "globalprotect",
    "pangp",
    "juniper",
    "pulse secure",
    "ivanti",
    "softether",
    "cloudflare warp",
    "warp",
    "windscribe",
    "private internet access",
    "pia",
    "ikev2",
    "l2tp",
    "sstp",
    "pptp",
    "wan miniport",
    "v2ray",
    "v2raytun",
    "v2box",
    "sing-box",
    "singbox",
    "throne",
    "clash",
    "flclash",
    "mihomo",
    "metatun",
    "hiddify",
    "hidify",
    "nekoray",
    "nekobox",
    "karing",
    "happ",
    "oblivion",
    "bepass",
    "mahsa",
    "psiphon",
    "lantern",
    "amnezia",
    "xray",
    "outline",
    "adguard",
    "shadowsocks",
    "purevpn",
    "tunnelbear",
    "hotspot",
    "astrill",
    "torguard",
    "airvpn",
    "netbird",
    "zscaler",
    "netskope",
    "twingate",
    "checkpoint",
    "sophos",
    "sonicwall",
    "vpn",
    "tun",
];

#[cfg(windows)]
const IGNORE_VIRTUAL_KEYWORDS: &[&str] = &[
    "loopback",
    "vethernet",
    "hyper-v",
    "wsl",
    "docker",
    "vmware",
    "virtualbox",
    "bluetooth",
    "teredo",
    "isatap",
    "kernel debug",
];

#[cfg(not(windows))]
const IGNORE_VIRTUAL_KEYWORDS: &[&str] = &[
    "loopback",
    "docker",
    "vmware",
    "virtualbox",
    "bluetooth",
    "veth",
    "virbr",
    "vmnet",
    "vboxnet",
    "podman",
    "cni",
    "flannel",
    "kube",
];

fn is_ignored_virtual(name: &str, description: &str) -> bool {
    let lower_name = name.to_lowercase();
    if lower_name == "lo"
        || lower_name == "lo0"
        || lower_name.starts_with("br-")
        || lower_name.starts_with("awdl")
        || lower_name.starts_with("llw")
        || lower_name.starts_with("anpi")
        || lower_name.starts_with("bridge")
        || lower_name.starts_with("gif")
        || lower_name.starts_with("stf")
        || lower_name.starts_with("xhc")
        || lower_name == "ap1"
    {
        return true;
    }
    let combined = format!("{} {}", name, description).to_lowercase();
    IGNORE_VIRTUAL_KEYWORDS.iter().any(|kw| combined.contains(kw))
}

fn classify_vpn(name: &str, description: &str, section_header: &str) -> (bool, Option<String>) {
    if is_ignored_virtual(name, description) {
        return (false, None);
    }

    let combined = format!("{} {}", name, description).to_lowercase();
    for kw in VPN_KEYWORDS {
        if combined.contains(kw) {
            return (true, Some(format!("Matched VPN adapter \"{}\"", kw)));
        }
    }

    let hdr = section_header.to_lowercase();
    if hdr.starts_with("ppp adapter")
        || hdr.starts_with("tunnel adapter")
        || hdr.starts_with("unknown adapter")
    {
        return (
            true,
            Some(format!("Detected Windows VPN/Tunnel adapter ({})", section_header)),
        );
    }

    (false, None)
}

#[cfg(any(windows, test))]
fn clean_ip(raw: &str) -> String {
    let mut s = raw.trim().to_string();
    for suffix in ["(Preferred)", "(preferred)", "(Tentative)", "(tentative)"] {
        s = s.replace(suffix, "");
    }
    if let Some((before, _)) = s.split_once('%') {
        s = before.to_string();
    }
    s.trim().to_string()
}

#[cfg(any(windows, test))]
fn parse_ipconfig_all(output: &str) -> Vec<NetworkAdapterSummary> {
    let mut adapters = Vec::new();
    let mut current_header = String::new();
    let mut current_name = String::new();
    let mut description = String::new();
    let mut media_disconnected = false;
    let mut ipv4: Vec<String> = Vec::new();
    let mut ipv6: Vec<String> = Vec::new();
    let mut dns: Vec<String> = Vec::new();
    let mut in_dns_block = false;

    let flush = |adapters: &mut Vec<NetworkAdapterSummary>,
                 current_header: &mut String,
                 current_name: &mut String,
                 description: &mut String,
                 media_disconnected: &mut bool,
                 ipv4: &mut Vec<String>,
                 ipv6: &mut Vec<String>,
                 dns: &mut Vec<String>,
                 in_dns_block: &mut bool| {
        if !current_name.is_empty() && !*media_disconnected && (!ipv4.is_empty() || !ipv6.is_empty()) {
            let (is_vpn, vpn_reason) = classify_vpn(current_name, description, current_header);
            adapters.push(NetworkAdapterSummary {
                name: current_name.clone(),
                description: if description.is_empty() {
                    current_name.clone()
                } else {
                    description.clone()
                },
                status: "Up".to_string(),
                ipv4_addresses: std::mem::take(ipv4),
                ipv6_addresses: std::mem::take(ipv6),
                dns_servers: std::mem::take(dns),
                is_vpn,
                vpn_reason,
            });
        }
        current_header.clear();
        current_name.clear();
        description.clear();
        *media_disconnected = false;
        ipv4.clear();
        ipv6.clear();
        dns.clear();
        *in_dns_block = false;
    };

    for raw_line in output.lines() {
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            in_dns_block = false;
            continue;
        }

        if !raw_line.starts_with(' ') && !raw_line.starts_with('\t') && trimmed.ends_with(':') {
            let header = &trimmed[..trimmed.len() - 1];
            if header.eq_ignore_ascii_case("windows ip configuration") {
                continue;
            }
            flush(
                &mut adapters,
                &mut current_header,
                &mut current_name,
                &mut description,
                &mut media_disconnected,
                &mut ipv4,
                &mut ipv6,
                &mut dns,
                &mut in_dns_block,
            );
            current_header = header.to_string();
            let lower = header.to_lowercase();
            if let Some(pos) = lower.find("adapter ") {
                current_name = header[pos + 8..].trim().to_string();
            } else {
                current_name = header.to_string();
            }
            continue;
        }

        if current_name.is_empty() {
            continue;
        }

        let colon_idx = trimmed.find(':');

        if in_dns_block && colon_idx.is_none() {
            let ip = clean_ip(trimmed);
            if !ip.is_empty() && !dns.contains(&ip) {
                dns.push(ip);
            }
            continue;
        }
        if in_dns_block && !trimmed.contains(". .") {
            let ip = clean_ip(trimmed);
            if ip.contains(':') && !dns.contains(&ip) {
                dns.push(ip);
                continue;
            }
        }

        in_dns_block = false;
        let Some(idx) = colon_idx else { continue };
        let key: String = trimmed[..idx]
            .replace('.', "")
            .trim()
            .to_lowercase();
        let val = trimmed[idx + 1..].trim();

        if (key == "media state" || key == "medienstatus" || key.contains("media"))
            && (val.to_lowercase().contains("disconnected")
                || val.to_lowercase().contains("getrennt")
                || val.to_lowercase().contains("отключен"))
        {
            media_disconnected = true;
        } else if key == "description"
            || key == "beschreibung"
            || key == "описание"
            || key == "açıklama"
            || key == "descripción"
        {
            description = val.to_string();
        } else if key == "ipv4 address"
            || key == "ip address"
            || key.contains("ipv4")
            || key == "ip-adresse"
            || key == "ip adresi"
        {
            let ip = clean_ip(val);
            if !ip.is_empty()
                && ip.parse::<std::net::Ipv4Addr>().is_ok()
                && !ip.starts_with("169.254.")
                && ip != "127.0.0.1"
            {
                ipv4.push(ip);
            }
        } else if key == "ipv6 address"
            || key == "temporary ipv6 address"
            || (key.contains("ipv6") && !key.contains("link-local") && !key.contains("verbindungslokal"))
        {
            let ip = clean_ip(val);
            if !ip.is_empty()
                && ip.parse::<std::net::Ipv6Addr>().is_ok()
                && !ip.to_lowercase().starts_with("fe80:")
                && ip != "::1"
            {
                ipv6.push(ip);
            }
        } else if key == "dns servers" || key.contains("dns-server") || key.contains("dns sunuc") {
            in_dns_block = true;
            let ip = clean_ip(val);
            if !ip.is_empty() && !dns.contains(&ip) {
                dns.push(ip);
            }
        }
    }

    flush(
        &mut adapters,
        &mut current_header,
        &mut current_name,
        &mut description,
        &mut media_disconnected,
        &mut ipv4,
        &mut ipv6,
        &mut dns,
        &mut in_dns_block,
    );

    adapters
}

/// Detects active VPN interfaces and physical adapters.
/// Returns `Ok(VpnStatus)` when OS interface enumeration succeeded, or `Err(reason)` if the
/// OS query transiently timed out/failed (so callers never misread a timeout as a VPN drop!).
#[cfg(windows)]
pub async fn try_detect_vpn_status() -> Result<VpnStatus, String> {
    let now = chrono::Utc::now().to_rfc3339();
    let res = run_exe("ipconfig.exe", &["/all"], 4000).await;
    if !res.ok || res.stdout.is_empty() {
        return Err(if res.stderr.is_empty() {
            "ipconfig.exe returned empty output".to_string()
        } else {
            res.stderr
        });
    }

    let all_adapters = parse_ipconfig_all(&res.stdout);
    Ok(finalize_vpn_status(all_adapters, now))
}

#[cfg(windows)]
pub async fn detect_vpn_status() -> VpnStatus {
    try_detect_vpn_status().await.unwrap_or_else(|_| VpnStatus {
        checked_at: chrono::Utc::now().to_rfc3339(),
        ..Default::default()
    })
}

#[cfg(target_os = "linux")]
fn read_linux_resolv_dns() -> Vec<String> {
    let mut dns = Vec::new();
    if let Ok(content) = std::fs::read_to_string("/etc/resolv.conf") {
        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("nameserver") {
                let ip = rest.split_whitespace().next().unwrap_or("");
                if !ip.is_empty() && !dns.contains(&ip.to_string()) {
                    dns.push(ip.to_string());
                }
            }
        }
    }
    dns
}

#[cfg(any(target_os = "linux", target_os = "macos", test))]
fn classify_unix_interface(name: &str, link_type: &str) -> (bool, Option<String>) {
    if is_ignored_virtual(name, link_type) {
        return (false, None);
    }
    let lower = name.to_lowercase();
    for prefix in [
        "tun", "tap", "wg", "ppp", "utun", "ipsec", "zt", "cscotun", "nordlynx", "mullvad",
        "proton", "tailscale", "warp", "cloudflare", "sing", "mihomo", "clash", "hiddify",
        "v2ray", "xray", "nekobox", "amnezia",
    ] {
        if lower.starts_with(prefix) {
            return (true, Some(format!("Matched VPN interface \"{}\"", name)));
        }
    }
    classify_vpn(name, link_type, "")
}

#[cfg(any(target_os = "linux", test))]
fn parse_linux_ip_addr_json(stdout: &str, system_dns: &[String]) -> Result<Vec<NetworkAdapterSummary>, String> {
    let Ok(ifaces) = serde_json::from_str::<Vec<serde_json::Value>>(stdout) else {
        return Err("Failed to parse ip -j addr output".to_string());
    };

    let mut all_adapters = Vec::new();
    for iface in ifaces {
        let name = iface
            .get("ifname")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        if name.is_empty() || name == "lo" {
            continue;
        }
        let link_type = iface
            .get("link_type")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let operstate = iface
            .get("operstate")
            .and_then(|v| v.as_str())
            .unwrap_or("UNKNOWN");
        if operstate.eq_ignore_ascii_case("DOWN") {
            continue;
        }

        let mut ipv4 = Vec::new();
        let mut ipv6 = Vec::new();
        if let Some(addr_info) = iface.get("addr_info").and_then(|v| v.as_array()) {
            for a in addr_info {
                let fam = a.get("family").and_then(|v| v.as_str()).unwrap_or("");
                let local = a.get("local").and_then(|v| v.as_str()).unwrap_or("");
                if local.is_empty() {
                    continue;
                }
                if fam == "inet" && !local.starts_with("127.") && !local.starts_with("169.254.") {
                    ipv4.push(local.to_string());
                } else if fam == "inet6"
                    && local != "::1"
                    && !local.to_lowercase().starts_with("fe80:")
                {
                    ipv6.push(local.to_string());
                }
            }
        }

        if ipv4.is_empty() && ipv6.is_empty() {
            continue;
        }

        let (is_vpn, vpn_reason) = classify_unix_interface(&name, &link_type);
        all_adapters.push(NetworkAdapterSummary {
            description: if link_type.is_empty() {
                name.clone()
            } else {
                format!("{} ({})", name, link_type)
            },
            name,
            status: "Up".to_string(),
            ipv4_addresses: ipv4,
            ipv6_addresses: ipv6,
            dns_servers: if is_vpn { system_dns.to_vec() } else { Vec::new() },
            is_vpn,
            vpn_reason,
        });
    }
    Ok(all_adapters)
}

#[cfg(target_os = "linux")]
pub async fn try_detect_vpn_status() -> Result<VpnStatus, String> {
    let now = chrono::Utc::now().to_rfc3339();
    let res = run_exe("ip", &["-j", "addr", "show", "up"], 4000).await;
    if !res.ok || res.stdout.is_empty() {
        return Err(if res.stderr.is_empty() {
            "ip addr returned empty output".to_string()
        } else {
            res.stderr
        });
    }

    let system_dns = read_linux_resolv_dns();
    let all_adapters = parse_linux_ip_addr_json(&res.stdout, &system_dns)?;
    Ok(finalize_vpn_status(all_adapters, now))
}

#[cfg(target_os = "macos")]
async fn read_macos_dns_servers() -> Vec<String> {
    let mut dns = Vec::new();
    let res = run_exe("scutil", &["--dns"], 2500).await;
    if res.ok {
        for line in res.stdout.lines() {
            let t = line.trim();
            if t.starts_with("nameserver[") {
                if let Some((_, val)) = t.split_once(':') {
                    let ip = val.trim();
                    if !ip.is_empty() && !dns.iter().any(|d| d == ip) {
                        dns.push(ip.to_string());
                    }
                }
            }
        }
    }
    dns
}

#[cfg(any(target_os = "macos", test))]
fn parse_macos_ifconfig(stdout: &str, system_dns: &[String]) -> Vec<NetworkAdapterSummary> {
    let mut all_adapters = Vec::new();
    let mut cur_name = String::new();
    let mut cur_is_up = false;
    let mut cur_inactive = false;
    let mut cur_p2p = false;
    let mut cur_ipv4: Vec<String> = Vec::new();
    let mut cur_ipv6: Vec<String> = Vec::new();

    let flush = |all_adapters: &mut Vec<NetworkAdapterSummary>,
                 cur_name: &mut String,
                 cur_is_up: &mut bool,
                 cur_inactive: &mut bool,
                 cur_p2p: &mut bool,
                 cur_ipv4: &mut Vec<String>,
                 cur_ipv6: &mut Vec<String>| {
        if !cur_name.is_empty()
            && *cur_is_up
            && !*cur_inactive
            && (!cur_ipv4.is_empty() || !cur_ipv6.is_empty())
        {
            let link_hint = if *cur_p2p { "pointopoint" } else { "ethernet" };
            let (is_vpn, vpn_reason) = classify_unix_interface(cur_name, link_hint);
            all_adapters.push(NetworkAdapterSummary {
                description: format!("{} ({})", cur_name, link_hint),
                name: cur_name.clone(),
                status: "Up".to_string(),
                ipv4_addresses: std::mem::take(cur_ipv4),
                ipv6_addresses: std::mem::take(cur_ipv6),
                dns_servers: if is_vpn { system_dns.to_vec() } else { Vec::new() },
                is_vpn,
                vpn_reason,
            });
        }
        cur_name.clear();
        *cur_is_up = false;
        *cur_inactive = false;
        *cur_p2p = false;
        cur_ipv4.clear();
        cur_ipv6.clear();
    };

    for raw in stdout.lines() {
        if !raw.starts_with(' ') && !raw.starts_with('\t') {
            if let Some((iface, rest)) = raw.split_once(':') {
                flush(
                    &mut all_adapters,
                    &mut cur_name,
                    &mut cur_is_up,
                    &mut cur_inactive,
                    &mut cur_p2p,
                    &mut cur_ipv4,
                    &mut cur_ipv6,
                );
                let name = iface.trim();
                if name != "lo0" && !rest.contains("LOOPBACK") {
                    cur_name = name.to_string();
                    cur_is_up = rest.contains("UP");
                    cur_p2p = rest.contains("POINTOPOINT");
                }
            }
            continue;
        }
        if cur_name.is_empty() {
            continue;
        }
        let t = raw.trim();
        if t.eq_ignore_ascii_case("status: inactive") {
            cur_inactive = true;
        } else if let Some(rest) = t.strip_prefix("inet ") {
            if let Some(ip) = rest.split_whitespace().next() {
                if ip.parse::<std::net::Ipv4Addr>().is_ok()
                    && !ip.starts_with("127.")
                    && !ip.starts_with("169.254.")
                {
                    cur_ipv4.push(ip.to_string());
                }
            }
        } else if let Some(rest) = t.strip_prefix("inet6 ") {
            if let Some(raw_ip) = rest.split_whitespace().next() {
                let ip = raw_ip.split('%').next().unwrap_or(raw_ip);
                if ip.parse::<std::net::Ipv6Addr>().is_ok()
                    && ip != "::1"
                    && !ip.to_lowercase().starts_with("fe80:")
                {
                    cur_ipv6.push(ip.to_string());
                }
            }
        }
    }

    flush(
        &mut all_adapters,
        &mut cur_name,
        &mut cur_is_up,
        &mut cur_inactive,
        &mut cur_p2p,
        &mut cur_ipv4,
        &mut cur_ipv6,
    );

    all_adapters
}

#[cfg(target_os = "macos")]
pub async fn try_detect_vpn_status() -> Result<VpnStatus, String> {
    let now = chrono::Utc::now().to_rfc3339();
    let res = run_exe("ifconfig", &["-u"], 4000).await;
    if !res.ok || res.stdout.is_empty() {
        return Err(if res.stderr.is_empty() {
            "ifconfig returned empty output".to_string()
        } else {
            res.stderr
        });
    }

    let system_dns = read_macos_dns_servers().await;
    let all_adapters = parse_macos_ifconfig(&res.stdout, &system_dns);
    Ok(finalize_vpn_status(all_adapters, now))
}

#[cfg(not(windows))]
pub async fn detect_vpn_status() -> VpnStatus {
    try_detect_vpn_status().await.unwrap_or_else(|_| VpnStatus {
        checked_at: chrono::Utc::now().to_rfc3339(),
        ..Default::default()
    })
}

fn finalize_vpn_status(all_adapters: Vec<NetworkAdapterSummary>, now: String) -> VpnStatus {
    let active_vpn = all_adapters
        .iter()
        .find(|a| a.is_vpn && (!a.ipv4_addresses.is_empty() || !a.ipv6_addresses.is_empty()))
        .cloned();

    let physical_adapters: Vec<NetworkAdapterSummary> = all_adapters
        .iter()
        .filter(|a| {
            !a.is_vpn
                && !is_ignored_virtual(&a.name, &a.description)
                && (!a.ipv4_addresses.is_empty() || !a.ipv6_addresses.is_empty())
        })
        .cloned()
        .collect();

    VpnStatus {
        connected: active_vpn.is_some(),
        adapter_name: active_vpn.as_ref().map(|a| a.name.clone()),
        adapter_description: active_vpn.as_ref().map(|a| a.description.clone()),
        vpn_ipv4: active_vpn.as_ref().and_then(|a| a.ipv4_addresses.first().cloned()),
        vpn_ipv6: active_vpn.as_ref().and_then(|a| a.ipv6_addresses.first().cloned()),
        vpn_dns_servers: active_vpn
            .as_ref()
            .map(|a| a.dns_servers.clone())
            .unwrap_or_default(),
        vpn_process_paths: Vec::new(),
        physical_adapters,
        all_adapters,
        checked_at: now,
    }
}

/// Known VPN / Proxy process names (used ONLY for privacy-safe diagnostic reports — never logs unrelated apps).
const DIAGNOSTIC_VPN_PROCESS_KEYWORDS: &[&str] = &[
    "v2ray",
    "xray",
    "sing-box",
    "singbox",
    "throne",
    "nekoray",
    "nekobox",
    "clash",
    "flclash",
    "mihomo",
    "hiddify",
    "karing",
    "happ",
    "oblivion",
    "bepass",
    "psiphon",
    "lantern",
    "wireguard",
    "openvpn",
    "proton",
    "mullvad",
    "nord",
    "expressvpn",
    "surfshark",
    "windscribe",
    "warp",
    "cloudflare",
    "tailscale",
    "zerotier",
    "outline",
    "amnezia",
    "adguard",
    "shadowsocks",
    "ss-local",
    "trojan",
    "tun2socks",
    "anyconnect",
    "forticlient",
    "globalprotect",
    "purevpn",
    "tunnelbear",
    "hotspot",
    "netbird",
];

/// Returns active OS System Proxy configuration (reveals if user's VPN runs in HTTP/SOCKS Proxy mode instead of TUN).
#[cfg(windows)]
pub fn detect_system_proxy_summary() -> String {
    let key = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings";
    let enabled = crate::win_utils::query_registry_value(key, "ProxyEnable")
        .value_data
        .unwrap_or_else(|| "0".to_string());
    let server = crate::win_utils::query_registry_value(key, "ProxyServer")
        .value_data
        .unwrap_or_default();
    let pac = crate::win_utils::query_registry_value(key, "AutoConfigURL")
        .value_data
        .unwrap_or_default();
    format!(
        "ProxyEnable={} | ProxyServer=\"{}\" | AutoConfigURL=\"{}\"",
        enabled,
        if server.is_empty() { "none" } else { &server },
        if pac.is_empty() { "none" } else { &pac }
    )
}

#[cfg(not(windows))]
pub fn detect_system_proxy_summary() -> String {
    let mut parts = Vec::new();
    for k in ["http_proxy", "https_proxy", "ALL_PROXY", "HTTP_PROXY", "HTTPS_PROXY"] {
        if let Ok(v) = std::env::var(k) {
            if !v.trim().is_empty() {
                parts.push(format!("{}={}", k, v.trim()));
            }
        }
    }
    if parts.is_empty() {
        "none (env)".to_string()
    } else {
        parts.join(" | ")
    }
}

/// Lists ONLY running known VPN/proxy process names (zero personal/unrelated apps logged).
pub async fn detect_running_vpn_processes() -> Vec<String> {
    let mut matched = Vec::new();
    #[cfg(windows)]
    {
        let out = run_exe("tasklist.exe", &["/FO", "CSV", "/NH"], 3000).await;
        if out.ok {
            for line in out.stdout.lines() {
                if let Some(first_col) = line.split(',').next() {
                    let proc_name = first_col.trim().trim_matches('"');
                    let lower = proc_name.to_lowercase();
                    if DIAGNOSTIC_VPN_PROCESS_KEYWORDS
                        .iter()
                        .any(|kw| lower.contains(kw))
                        && !matched.iter().any(|m: &String| m.eq_ignore_ascii_case(proc_name))
                    {
                        matched.push(proc_name.to_string());
                    }
                }
            }
        }
    }
    #[cfg(target_os = "linux")]
    {
        if let Ok(entries) = std::fs::read_dir("/proc") {
            for entry in entries.flatten() {
                let name = entry.file_name();
                if !name.to_string_lossy().chars().all(|c| c.is_ascii_digit()) {
                    continue;
                }
                if let Ok(comm) = std::fs::read_to_string(entry.path().join("comm")) {
                    let proc_name = comm.trim();
                    let lower = proc_name.to_lowercase();
                    if DIAGNOSTIC_VPN_PROCESS_KEYWORDS
                        .iter()
                        .any(|kw| lower.contains(kw))
                        && !matched.iter().any(|m: &String| m.eq_ignore_ascii_case(proc_name))
                    {
                        matched.push(proc_name.to_string());
                    }
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let out = run_exe("ps", &["-eo", "comm"], 3000).await;
        if out.ok {
            for line in out.stdout.lines().skip(1) {
                let raw = line.trim();
                let proc_name = raw.rsplit('/').next().unwrap_or(raw).trim();
                let lower = proc_name.to_lowercase();
                if !proc_name.is_empty()
                    && DIAGNOSTIC_VPN_PROCESS_KEYWORDS
                        .iter()
                        .any(|kw| lower.contains(kw))
                    && !matched.iter().any(|m: &String| m.eq_ignore_ascii_case(proc_name))
                {
                    matched.push(proc_name.to_string());
                }
            }
        }
    }
    matched.sort();
    matched
}

/// Collects a compact, sanitized raw interface summary (no MAC addresses, no PC hostnames)
/// so undetected VPN adapters or non-English Windows `ipconfig` labels can be diagnosed instantly.
pub async fn collect_sanitized_interface_dump() -> String {
    #[cfg(windows)]
    {
        let res = run_exe("ipconfig.exe", &["/all"], 4000).await;
        if !res.ok || res.stdout.is_empty() {
            return format!("(ipconfig /all unavailable: {})", res.stderr);
        }
        let mut lines = Vec::new();
        for raw in res.stdout.lines() {
            let t = raw.trim();
            if t.is_empty() {
                continue;
            }
            // Adapter section header
            if !raw.starts_with(' ') && !raw.starts_with('\t') && t.ends_with(':') {
                if !t.to_lowercase().contains("ip configuration") {
                    lines.push(format!("\n  {}", t));
                }
                continue;
            }
            let lower = t.to_lowercase();
            // Skip privacy-sensitive lines (MAC / Host Name / Suffix / Lease)
            if lower.contains("physical address")
                || lower.contains("physische adresse")
                || lower.contains("host name")
                || lower.contains("hostname")
                || lower.contains("dns suffix")
                || lower.contains("dhcpv6")
                || lower.contains("lease")
            {
                continue;
            }
            // Keep adapter description, media state, IPv4, IPv6, gateway, DNS
            if lower.contains("description")
                || lower.contains("beschreibung")
                || lower.contains("описание")
                || lower.contains("media state")
                || lower.contains("medienstatus")
                || lower.contains("ipv4")
                || lower.contains("ipv6")
                || lower.contains("default gateway")
                || lower.contains("standardgateway")
                || lower.contains("dns server")
            {
                lines.push(format!("    {}", t));
            }
        }
        if lines.is_empty() {
            "(no adapters parsed)".to_string()
        } else {
            lines.join("\n")
        }
    }
    #[cfg(target_os = "linux")]
    {
        let res = run_exe("ip", &["-brief", "addr"], 3000).await;
        if res.ok && !res.stdout.is_empty() {
            res.stdout
                .lines()
                .map(|l| format!("  {}", l))
                .collect::<Vec<_>>()
                .join("\n")
        } else {
            format!("(ip -brief addr unavailable: {})", res.stderr)
        }
    }
    #[cfg(target_os = "macos")]
    {
        let res = run_exe("ifconfig", &["-u"], 3000).await;
        if res.ok && !res.stdout.is_empty() {
            let mut lines = Vec::new();
            for raw in res.stdout.lines() {
                if !raw.starts_with(' ') && !raw.starts_with('\t') {
                    lines.push(format!("  {}", raw.trim()));
                } else {
                    let t = raw.trim();
                    if t.starts_with("inet ") || t.starts_with("inet6 ") || t.starts_with("status:") {
                        lines.push(format!("    {}", t));
                    }
                }
            }
            lines.join("\n")
        } else {
            format!("(ifconfig unavailable: {})", res.stderr)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_ipconfig_parses_multilingual_vpn_and_ignores_virtual_and_disconnected() {
        let sample = "\
Windows-IP-Konfiguration

Ethernet-Adapter vEthernet (WSL):
   Beschreibung. . . . . . . . . . . : Hyper-V Virtual Ethernet Adapter
   IPv4-Adresse  . . . . . . . . . . : 172.24.0.1(Preferred)

Drahtlos-LAN-Adapter WLAN:
   Beschreibung. . . . . . . . . . . : Intel(R) Wi-Fi 6E AX211
   IPv4-Adresse  . . . . . . . . . . : 192.168.1.42(Preferred)
   Verbindungslokale IPv6-Adresse  . : fe80::1234%11(Preferred)

Ethernet-Adapter Ethernet:
   Medienstatus. . . . . . . . . . . : Medium getrennt
   Beschreibung. . . . . . . . . . . : Realtek PCIe GbE
   IPv4-Adresse  . . . . . . . . . . : 169.254.10.20

Unbekannter Adapter singbox_tun:
   Beschreibung. . . . . . . . . . . : Wintun Userspace Tunnel
   IPv4-Adresse  . . . . . . . . . . : 172.19.0.1(Preferred)
   DNS-Server  . . . . . . . . . . . : 1.1.1.1
                                       9.9.9.9
";
        let adapters = parse_ipconfig_all(sample);
        let status = finalize_vpn_status(adapters, "now".into());
        assert!(status.connected);
        assert_eq!(status.vpn_ipv4.as_deref(), Some("172.19.0.1"));
        assert_eq!(status.vpn_dns_servers, vec!["1.1.1.1", "9.9.9.9"]);
        assert_eq!(status.physical_adapters.len(), 1);
        assert_eq!(status.physical_adapters[0].name, "WLAN");
    }

    #[test]
    fn linux_ip_json_detects_vpn_and_filters_docker_veth_and_down() {
        let sample = r#"[
            {"ifname":"lo","link_type":"loopback","operstate":"UNKNOWN","addr_info":[{"family":"inet","local":"127.0.0.1"}]},
            {"ifname":"docker0","link_type":"ether","operstate":"UP","addr_info":[{"family":"inet","local":"172.17.0.1"}]},
            {"ifname":"br-9f8e7d","link_type":"ether","operstate":"UP","addr_info":[{"family":"inet","local":"172.18.0.1"}]},
            {"ifname":"eth1","link_type":"ether","operstate":"DOWN","addr_info":[{"family":"inet","local":"192.168.5.5"}]},
            {"ifname":"wlan0","link_type":"ether","operstate":"UP","addr_info":[{"family":"inet","local":"192.168.1.50"},{"family":"inet6","local":"fe80::1"}]},
            {"ifname":"wg0","link_type":"none","operstate":"UNKNOWN","addr_info":[{"family":"inet","local":"10.66.66.2"}]}
        ]"#;
        let adapters = parse_linux_ip_addr_json(sample, &["1.1.1.1".into()]).unwrap();
        let status = finalize_vpn_status(adapters, "now".into());
        assert!(status.connected);
        assert_eq!(status.adapter_name.as_deref(), Some("wg0"));
        assert_eq!(status.vpn_ipv4.as_deref(), Some("10.66.66.2"));
        assert_eq!(status.physical_adapters.len(), 1);
        assert_eq!(status.physical_adapters[0].name, "wlan0");
    }

    #[test]
    fn macos_ifconfig_ignores_link_local_system_utun_and_detects_real_vpn() {
        // Case 1: No VPN connected — macOS still has system utun0/utun1 with fe80:: and awdl0/llw0!
        let no_vpn = "\
lo0: flags=8049<UP,LOOPBACK,RUNNING,MULTICAST> mtu 16384
\tinet 127.0.0.1 netmask 0xff000000
en0: flags=8863<UP,BROADCAST,SMART,RUNNING,SIMPLEX,MULTICAST> mtu 1500
\tinet 192.168.1.77 netmask 0xffffff00 broadcast 192.168.1.255
\tinet6 fe80::aede:48ff:fe00:1122%en0 prefixlen 64
\tstatus: active
awdl0: flags=8843<UP,BROADCAST,RUNNING,SIMPLEX,MULTICAST> mtu 1500
\tinet6 fe80::1%awdl0 prefixlen 64
\tstatus: active
utun0: flags=8051<UP,POINTOPOINT,RUNNING,MULTICAST> mtu 1380
\tinet6 fe80::abc:def%utun0 prefixlen 64
en1: flags=8863<UP,BROADCAST,SMART,RUNNING,SIMPLEX,MULTICAST> mtu 1500
\tinet 10.0.0.5 netmask 0xffffff00
\tstatus: inactive
";
        let st1 = finalize_vpn_status(parse_macos_ifconfig(no_vpn, &[]), "now".into());
        assert!(!st1.connected, "Link-local macOS system utun0 must NEVER false-positive as VPN!");
        assert_eq!(st1.physical_adapters.len(), 1);
        assert_eq!(st1.physical_adapters[0].name, "en0");

        // Case 2: Active VPN on utun3 with IPv4
        let with_vpn = format!(
            "{}utun3: flags=8051<UP,POINTOPOINT,RUNNING,MULTICAST> mtu 1420\n\tinet 10.8.0.2 --> 10.8.0.1 netmask 0xffffffff\n",
            no_vpn
        );
        let st2 = finalize_vpn_status(parse_macos_ifconfig(&with_vpn, &["1.1.1.1".into()]), "now".into());
        assert!(st2.connected);
        assert_eq!(st2.adapter_name.as_deref(), Some("utun3"));
        assert_eq!(st2.vpn_ipv4.as_deref(), Some("10.8.0.2"));
        assert_eq!(st2.physical_adapters.len(), 1);
        assert_eq!(st2.physical_adapters[0].name, "en0");
    }
}
