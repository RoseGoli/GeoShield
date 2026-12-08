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
    "sing-box",
    "singbox",
    "clash",
    "mihomo",
    "hiddify",
    "nekoray",
    "nekobox",
    "amnezia",
    "xray",
    "outline",
    "adguard",
    "shadowsocks",
    "vpn",
    "tun",
];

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

fn is_ignored_virtual(name: &str, description: &str) -> bool {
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

        if key == "media state" && val.to_lowercase().contains("disconnected") {
            media_disconnected = true;
        } else if key == "description" {
            description = val.to_string();
        } else if key == "ipv4 address" || key == "ip address" {
            let ip = clean_ip(val);
            if !ip.is_empty() && !ip.starts_with("169.254.") && ip != "127.0.0.1" {
                ipv4.push(ip);
            }
        } else if key == "ipv6 address" || key == "temporary ipv6 address" {
            let ip = clean_ip(val);
            if !ip.is_empty() && !ip.to_lowercase().starts_with("fe80:") && ip != "::1" {
                ipv6.push(ip);
            }
        } else if key == "dns servers" {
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

pub async fn detect_vpn_status() -> VpnStatus {
    let now = chrono::Utc::now().to_rfc3339();
    let res = run_exe("ipconfig.exe", &["/all"], 4000).await;
    if !res.ok || res.stdout.is_empty() {
        return VpnStatus {
            checked_at: now,
            ..Default::default()
        };
    }

    let all_adapters = parse_ipconfig_all(&res.stdout);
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
        vpn_dns_servers: active_vpn.as_ref().map(|a| a.dns_servers.clone()).unwrap_or_default(),
        vpn_process_paths: Vec::new(),
        physical_adapters,
        all_adapters,
        checked_at: now,
    }
}
