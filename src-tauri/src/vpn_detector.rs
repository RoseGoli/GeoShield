use crate::models::{GeoLocationInfo, NetworkAdapterSummary, VpnStatus};
use crate::win_utils::run_exe;

const VPN_KEYWORDS: &[&str] = &[
    "wireguard",
    "wiresock",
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
    "v2rayn",
    "v2box",
    "sing-box",
    "singbox",
    "sing-tun",
    "singtun",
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
    "amneziawg",
    "netch",
    "tun2socks",
    "tun2proxy",
    "hysteria",
    "tuic",
    "juicity",
    "geph",
    "pritunl",
    "viscosity",
    "ipvanish",
    "vyprvpn",
    "strongvpn",
    "hide.me",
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
    let mut status = finalize_vpn_status(all_adapters, now);
    if !status.connected {
        if let Some((label, desc)) = detect_active_system_proxy().await {
            status.connected = true;
            status.detection_mode = "proxy".to_string();
            status.adapter_name = Some(label);
            status.adapter_description = Some(desc);
        }
    }
    Ok(status)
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
    let mut status = finalize_vpn_status(all_adapters, now);
    if !status.connected {
        if let Some((label, desc)) = detect_active_system_proxy().await {
            status.connected = true;
            status.detection_mode = "proxy".to_string();
            status.adapter_name = Some(label);
            status.adapter_description = Some(desc);
        }
    }
    Ok(status)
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
    let mut status = finalize_vpn_status(all_adapters, now);
    if !status.connected {
        if let Some((label, desc)) = detect_active_system_proxy().await {
            status.connected = true;
            status.detection_mode = "proxy".to_string();
            status.adapter_name = Some(label);
            status.adapter_description = Some(desc);
        }
    }
    Ok(status)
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
        detection_mode: if active_vpn.is_some() {
            "tunnel".to_string()
        } else {
            "none".to_string()
        },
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
    "v2rayn",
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
    "wiresock",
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
    "amneziawg",
    "netch",
    "proxifier",
    "adguard",
    "shadowsocks",
    "ss-local",
    "trojan",
    "tun2socks",
    "tun2proxy",
    "hysteria",
    "tuic",
    "juicity",
    "geph",
    "pritunl",
    "viscosity",
    "snowflake",
    "gost",
    "naive",
    "anyconnect",
    "forticlient",
    "globalprotect",
    "purevpn",
    "tunnelbear",
    "hotspot",
    "netbird",
];

/// Well-known cloud / VPS / datacenter / commercial VPN ISP & ASN organization keywords.
/// Carefully excludes generic residential telecom terms so home ISPs NEVER false-positive.
const VPN_OR_DATACENTER_ISP_KEYWORDS: &[&str] = &[
    "g-core",
    "gcore",
    "hetzner",
    "digitalocean",
    "ovh",
    "vultr",
    "linode",
    "akamai",
    "amazon",
    "aws",
    "google cloud",
    "microsoft azure",
    "oracle cloud",
    "alibaba cloud",
    "tencent cloud",
    "ibm cloud",
    "huawei cloud",
    "cloudflare",
    "m247",
    "datacamp",
    "contabo",
    "leaseweb",
    "scaleway",
    "upcloud",
    "kamatera",
    "choopa",
    "clouvider",
    "packethub",
    "mullvad",
    "proton",
    "nordvpn",
    "surfshark",
    "expressvpn",
    "cyberghost",
    "private internet access",
    "windscribe",
    "pq hosting",
    "aeza",
    "melbicom",
    "stark industries",
    "frantech",
    "buyvm",
    "worldstream",
    "servers.com",
    "tzulo",
    "gsl networks",
    "xtom",
    "racknerd",
    "greencloud",
    "hostinger",
    "ionos",
    "strato",
    "netcup",
    "timeweb",
    "selectel",
    "firstvds",
    "vdsina",
    "hostvds",
    "dmit",
    "bandwagon",
    "colocrossing",
    "quadranet",
    "psychz",
    "serverius",
    "nforce",
    "31173",
    "datapacket",
    "cdn77",
    "bunny",
    "fastly",
    "limestone",
    "hivelocity",
    "interserver",
    "oktawave",
    "plusserver",
    "myloc",
    "webtropia",
    "hostkey",
    "edis",
    "flokinet",
    "njalla",
    "feral",
    "seedbox",
    "hosting",
    "datacenter",
    "data center",
    "colocation",
    "vpn",
    "proxy",
    "vps",
];

pub fn is_known_vpn_or_datacenter_isp(isp: &str, org: &str) -> bool {
    let combined = format!("{} {}", isp, org).to_lowercase();
    VPN_OR_DATACENTER_ISP_KEYWORDS
        .iter()
        .any(|kw| combined.contains(kw))
}

/// Parses an OS proxy string (`127.0.0.1:10808`, `http=127.0.0.1:10809;https=...`,
/// `socks5://127.0.0.1:10808`, `[::1]:10808`) into `(host, port)`.
pub fn parse_proxy_endpoint(raw: &str) -> Option<(String, u16)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Handle semicolon-delimited Windows scheme mappings like "http=127.0.0.1:10809;https=127.0.0.1:10809"
    let mut candidates: Vec<&str> = Vec::new();
    if trimmed.contains(';') {
        for part in trimmed.split(';') {
            let p = part.trim();
            if let Some((_, rhs)) = p.split_once('=') {
                candidates.push(rhs.trim());
            } else if !p.is_empty() {
                candidates.push(p);
            }
        }
    } else if let Some((_, rhs)) = trimmed.split_once('=') {
        candidates.push(rhs.trim());
    } else {
        candidates.push(trimmed);
    }

    for cand in candidates {
        let no_scheme = cand
            .split_once("://")
            .map(|(_, rest)| rest)
            .unwrap_or(cand);
        let authority = no_scheme.split('/').next().unwrap_or(no_scheme);
        let host_port = authority.rsplit('@').next().unwrap_or(authority).trim();

        if let Some(rest) = host_port.strip_prefix('[') {
            if let Some((host, port_str)) = rest.split_once("]:") {
                if let Ok(port) = port_str.parse::<u16>() {
                    if !host.is_empty() && port > 0 {
                        return Some((host.to_string(), port));
                    }
                }
            }
        } else if let Some((host, port_str)) = host_port.rsplit_once(':') {
            if let Ok(port) = port_str.parse::<u16>() {
                if !host.is_empty() && port > 0 {
                    return Some((host.to_string(), port));
                }
            }
        }
    }
    None
}

fn is_loopback_host(host: &str) -> bool {
    let h = host.trim().to_lowercase();
    h == "127.0.0.1" || h == "localhost" || h == "::1" || h == "0.0.0.0" || h.starts_with("127.")
}

async fn is_tcp_endpoint_reachable(host: &str, port: u16) -> bool {
    let target = if host.contains(':') {
        format!("[{}]:{}", host, port)
    } else {
        format!("{}:{}", host, port)
    };
    tokio::time::timeout(
        std::time::Duration::from_millis(250),
        tokio::net::TcpStream::connect(target),
    )
    .await
    .map(|r| r.is_ok())
    .unwrap_or(false)
}

/// Detects an actively enabled & reachable OS System Proxy (e.g., Throne / Nekoray / v2rayN /
/// Clash / Hiddify running in System Proxy mode instead of TUN mode).
#[cfg(windows)]
pub async fn detect_active_system_proxy() -> Option<(String, String)> {
    let key = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\Internet Settings";
    let enabled_raw = crate::win_utils::query_registry_value(key, "ProxyEnable")
        .value_data
        .unwrap_or_default();
    let enabled = enabled_raw.trim() == "1"
        || enabled_raw.trim().eq_ignore_ascii_case("0x1")
        || enabled_raw.trim().eq_ignore_ascii_case("0x00000001");

    if enabled {
        let server = crate::win_utils::query_registry_value(key, "ProxyServer")
            .value_data
            .unwrap_or_default();
        if let Some((host, port)) = parse_proxy_endpoint(&server) {
            if !is_loopback_host(&host) || is_tcp_endpoint_reachable(&host, port).await {
                return Some((
                    format!("System Proxy ({}:{})", host, port),
                    format!("Active Windows System Proxy ({})", server.trim()),
                ));
            }
        }
    }

    let pac = crate::win_utils::query_registry_value(key, "AutoConfigURL")
        .value_data
        .unwrap_or_default();
    let pac_trimmed = pac.trim();
    if !pac_trimmed.is_empty()
        && (pac_trimmed.starts_with("http://") || pac_trimmed.starts_with("https://"))
    {
        if let Some((host, port)) = parse_proxy_endpoint(pac_trimmed) {
            if !is_loopback_host(&host) || is_tcp_endpoint_reachable(&host, port).await {
                return Some((
                    "System Proxy (PAC)".to_string(),
                    format!("Active Windows AutoConfigURL ({})", pac_trimmed),
                ));
            }
        } else if !pac_trimmed.contains("127.0.0.1") && !pac_trimmed.contains("localhost") {
            return Some((
                "System Proxy (PAC)".to_string(),
                format!("Active Windows AutoConfigURL ({})", pac_trimmed),
            ));
        }
    }

    None
}

#[cfg(not(windows))]
pub async fn detect_active_system_proxy() -> Option<(String, String)> {
    for k in ["ALL_PROXY", "all_proxy", "HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy"] {
        if let Ok(val) = std::env::var(k) {
            if let Some((host, port)) = parse_proxy_endpoint(&val) {
                if !is_loopback_host(&host) || is_tcp_endpoint_reachable(&host, port).await {
                    return Some((
                        format!("System Proxy ({}:{})", host, port),
                        format!("Active {} proxy ({})", k, val.trim()),
                    ));
                }
            }
        }
    }
    None
}

/// Checks if a transparent-capable VPN driver/process is present locally on the host
/// (e.g., WireSock Virtual Adapter installed in transparent NDIS filter mode, or a running VPN client).
pub async fn detect_local_vpn_presence() -> bool {
    #[cfg(windows)]
    {
        if !detect_running_vpn_processes().await.is_empty() {
            return true;
        }
        let res = run_exe("ipconfig.exe", &["/all"], 3000).await;
        if res.ok {
            let lower = res.stdout.to_lowercase();
            return lower.contains("wiresock")
                || lower.contains("wintun")
                || lower.contains("wireguard")
                || lower.contains("sing-tun");
        }
        false
    }
    #[cfg(not(windows))]
    {
        !detect_running_vpn_processes().await.is_empty()
    }
}

/// Pure, live-clock-independent check for whether two timezone IDs (Windows or IANA) represent
/// the same timezone or UTC standard offset. Unlike `timezone::are_equivalent_timezones`, this
/// NEVER reads the mutated live OS clock, so comparing `original_os_tz` against `geo` stays
/// accurate even after GeoShield has already changed the live system timezone.
fn are_timezones_equivalent_pure(tz_a: &str, tz_b: &str) -> bool {
    let a = tz_a.trim();
    let b = tz_b.trim();
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if a.eq_ignore_ascii_case(b) {
        return true;
    }
    let norm_a = crate::presets::iana_to_windows_timezone(a).unwrap_or(a);
    let norm_b = crate::presets::iana_to_windows_timezone(b).unwrap_or(b);
    if norm_a.eq_ignore_ascii_case(norm_b) {
        return true;
    }
    if let (Some(off_a), Some(off_b)) = (
        crate::presets::windows_tz_std_offset(norm_a),
        crate::presets::windows_tz_std_offset(norm_b),
    ) {
        return off_a == off_b;
    }
    false
}

/// Infers an active Transparent/Packet-Filter VPN (such as WireSock NDIS LWF mode, WFP/WinDivert)
/// or Upstream VPN (router / Android-iOS mobile hotspot VPN) when no local TUN adapter or OS proxy
/// is active, while strictly avoiding false positives on residential ISPs.
pub fn infer_transparent_or_upstream_vpn(
    geo: &GeoLocationInfo,
    baseline_isp_geo: Option<&GeoLocationInfo>,
    original_os_tz: Option<&str>,
    has_local_vpn_presence: bool,
) -> Option<(String, String)> {
    // 1. Session country shift from previously observed non-VPN ISP baseline (e.g. IR -> DE)
    if let Some(base) = baseline_isp_geo {
        if !base.country_code.is_empty()
            && !geo.country_code.is_empty()
            && !base.country_code.eq_ignore_ascii_case(&geo.country_code)
        {
            return Some((
                "Transparent / Upstream VPN".to_string(),
                format!(
                    "GeoIP shifted {} -> {} ({})",
                    base.country_code, geo.country_code, geo.isp
                ),
            ));
        }

        // 2. Same-country shift from residential ISP to a known VPN/datacenter ISP
        if base.ip != geo.ip
            && !is_known_vpn_or_datacenter_isp(&base.isp, &base.org)
            && is_known_vpn_or_datacenter_isp(&geo.isp, &geo.org)
        {
            return Some((
                "Transparent / Upstream VPN".to_string(),
                format!(
                    "GeoIP switched to {} ({}, {})",
                    geo.isp, geo.city, geo.country_code
                ),
            ));
        }
    }

    // 3. Cold-start detection: known VPN/datacenter ISP corroborated by EITHER
    //    (a) original OS timezone differing from GeoIP timezone, OR
    //    (b) local VPN client/transparent driver presence on the machine (e.g. WireSock / Throne).
    //    Residential ISPs NEVER pass this gate, preventing false positives when Windows TZ is misconfigured.
    if is_known_vpn_or_datacenter_isp(&geo.isp, &geo.org) {
        let tz_mismatch = original_os_tz
            .filter(|tz| !tz.trim().is_empty() && !tz.eq_ignore_ascii_case("Unknown"))
            .map(|orig_tz| {
                let target_win_tz = geo
                    .windows_timezone
                    .as_deref()
                    .or_else(|| crate::presets::iana_to_windows_timezone(&geo.iana_timezone));
                let matches_win = target_win_tz
                    .map(|wt| are_timezones_equivalent_pure(orig_tz, wt))
                    .unwrap_or(false);
                let matches_iana = are_timezones_equivalent_pure(orig_tz, &geo.iana_timezone);
                !matches_win && !matches_iana
            })
            .unwrap_or(false);

        if tz_mismatch || has_local_vpn_presence {
            return Some((
                "Transparent / Upstream VPN".to_string(),
                format!("Verified via {} ({}, {})", geo.isp, geo.city, geo.country_code),
            ));
        }
    }

    None
}

/// Applies Layer-3 Transparent / Upstream VPN detection onto a `VpnStatus` when no TUN or Proxy
/// was matched. Returns `true` if `status` was promoted to connected.
pub fn apply_transparent_vpn_overlay(
    status: &mut VpnStatus,
    geo: Option<&GeoLocationInfo>,
    baseline_isp_geo: Option<&GeoLocationInfo>,
    original_os_tz: Option<&str>,
    has_local_vpn_presence: bool,
) -> bool {
    if status.connected {
        return false;
    }
    let Some(geo) = geo else {
        return false;
    };
    if let Some((label, desc)) =
        infer_transparent_or_upstream_vpn(geo, baseline_isp_geo, original_os_tz, has_local_vpn_presence)
    {
        status.connected = true;
        status.detection_mode = "transparent".to_string();
        status.adapter_name = Some(label);
        status.adapter_description = Some(desc);
        return true;
    }
    false
}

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

    fn make_geo(ip: &str, city: &str, cc: &str, iana: &str, win_tz: Option<&str>, isp: &str) -> GeoLocationInfo {
        GeoLocationInfo {
            ip: ip.to_string(),
            ipv6: None,
            country: cc.to_string(),
            country_code: cc.to_string(),
            region: String::new(),
            city: city.to_string(),
            latitude: 0.0,
            longitude: 0.0,
            iana_timezone: iana.to_string(),
            windows_timezone: win_tz.map(|s| s.to_string()),
            utc_offset: String::new(),
            isp: isp.to_string(),
            org: isp.to_string(),
            asn: String::new(),
            provider: "ip.realix.pro".to_string(),
            fetched_at: "2026-12-14T20:18:34Z".to_string(),
        }
    }

    #[test]
    fn transparent_and_upstream_vpn_detected_from_diagnostic_scenario_without_false_positives() {
        // Exact replay of GeoShield-Diagnostics-20261214-201834.txt:
        // Only physical Wi-Fi active; WireSock Virtual Adapter is Media disconnected (transparent NDIS mode)
        // or traffic exits via upstream router/hotspot VPN to Germany (G-Core Labs S.A.).
        let ipconfig_dump = "\
Windows IP Configuration

Unknown adapter Local Area Connection:
   Media State . . . . . . . . . . . : Media disconnected
   Description . . . . . . . . . . . : WireSock Virtual Adapter

Wireless LAN adapter Wi-Fi:
   Description . . . . . . . . . . . : MediaTek Wi-Fi 6 MT7921 Wireless LAN Card
   Link-local IPv6 Address . . . . . : fe80::c285:59b8:73b7:8cdb%6(Preferred)
   IPv4 Address. . . . . . . . . . . : 10.108.38.232(Preferred)
   Default Gateway . . . . . . . . . : 10.108.38.33
   DNS Servers . . . . . . . . . . . : 10.108.38.33
";
        let iran_isp = make_geo(
            "86.55.234.67",
            "Tehran",
            "IR",
            "Asia/Tehran",
            Some("Iran Standard Time"),
            "Iran Telecommunication Company",
        );
        let germany_vpn = make_geo(
            "202.78.173.36",
            "Eschborn",
            "DE",
            "Europe/Berlin",
            Some("W. Europe Standard Time"),
            "G-Core Labs S.A.",
        );

        // Case 1: Session shift (IR -> DE) with no active TUN adapter
        let mut st_shift = finalize_vpn_status(parse_ipconfig_all(ipconfig_dump), "now".into());
        assert!(!st_shift.connected);
        assert!(apply_transparent_vpn_overlay(
            &mut st_shift,
            Some(&germany_vpn),
            Some(&iran_isp),
            Some("Iran Standard Time"),
            false,
        ));
        assert!(st_shift.connected);
        assert_eq!(st_shift.detection_mode, "transparent");

        // Case 2: Cold start already on WireSock Transparent / Hotspot VPN (no prior baseline!)
        let mut st_cold = finalize_vpn_status(parse_ipconfig_all(ipconfig_dump), "now".into());
        assert!(apply_transparent_vpn_overlay(
            &mut st_cold,
            Some(&germany_vpn),
            None,
            Some("Iran Standard Time"),
            false,
        ));
        assert!(st_cold.connected);
        assert_eq!(st_cold.detection_mode, "transparent");

        // Case 3: Same-country transparent VPN (DE user + DE G-Core server + WireSock/Throne present)
        let mut st_same_country = finalize_vpn_status(parse_ipconfig_all(ipconfig_dump), "now".into());
        assert!(apply_transparent_vpn_overlay(
            &mut st_same_country,
            Some(&germany_vpn),
            None,
            Some("W. Europe Standard Time"),
            true,
        ));
        assert!(st_same_country.connected);

        // Case 4 (NO FALSE POSITIVE): Iranian user with misconfigured US Windows TZ on residential ISP
        let mut st_no_vpn_tz_mismatch = finalize_vpn_status(parse_ipconfig_all(ipconfig_dump), "now".into());
        assert!(!apply_transparent_vpn_overlay(
            &mut st_no_vpn_tz_mismatch,
            Some(&iran_isp),
            None,
            Some("Pacific Standard Time"),
            true,
        ));
        assert!(!st_no_vpn_tz_mismatch.connected);

        // Case 5 (NO FALSE POSITIVE): Normal home user matching timezone, residential ISP
        let mut st_home = finalize_vpn_status(parse_ipconfig_all(ipconfig_dump), "now".into());
        assert!(!apply_transparent_vpn_overlay(
            &mut st_home,
            Some(&iran_isp),
            Some(&iran_isp),
            Some("Iran Standard Time"),
            false,
        ));
        assert!(!st_home.connected);
    }

    #[test]
    fn proxy_endpoint_parser_handles_windows_and_unix_formats() {
        assert_eq!(
            parse_proxy_endpoint("127.0.0.1:10808"),
            Some(("127.0.0.1".to_string(), 10808))
        );
        assert_eq!(
            parse_proxy_endpoint("http=127.0.0.1:10809;https=127.0.0.1:10809"),
            Some(("127.0.0.1".to_string(), 10809))
        );
        assert_eq!(
            parse_proxy_endpoint("socks5://[::1]:10808"),
            Some(("::1".to_string(), 10808))
        );
        assert_eq!(
            parse_proxy_endpoint("http://127.0.0.1:7890/pac"),
            Some(("127.0.0.1".to_string(), 7890))
        );
        assert_eq!(parse_proxy_endpoint(""), None);
        assert_eq!(parse_proxy_endpoint("invalid-no-port"), None);
    }
}
