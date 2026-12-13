use crate::models::GeoLocationInfo;
use crate::presets::iana_to_windows_timezone;
use serde_json::Value;
use std::time::Duration;

fn make_client(timeout_ms: u64) -> Option<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_millis(timeout_ms))
        .user_agent(format!("GeoShield/{}", crate::models::APP_VERSION))
        .build()
        .ok()
}

/// IPv4-preferred client for primary GeoIP detection so dual-stack VPN tunnels (e.g. v2RayTun /
/// sing-box) don't alternate randomly between IPv4 and IPv6 addresses on every periodic poll.
fn make_ipv4_client(timeout_ms: u64) -> Option<reqwest::Client> {
    reqwest::Client::builder()
        .local_address(Some(std::net::IpAddr::V4(std::net::Ipv4Addr::UNSPECIFIED)))
        .timeout(Duration::from_millis(timeout_ms))
        .user_agent(format!("GeoShield/{}", crate::models::APP_VERSION))
        .build()
        .ok()
        .or_else(|| make_client(timeout_ms))
}

fn str_field(v: &Value, key: &str, default: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .map(|s| s.to_string())
        .unwrap_or_else(|| default.to_string())
}

fn num_field(v: &Value, key: &str) -> f64 {
    v.get(key)
        .and_then(|x| x.as_f64().or_else(|| x.as_str().and_then(|s| s.parse().ok())))
        .unwrap_or(0.0)
}

async fn fetch_json(client: &reqwest::Client, url: &str) -> Option<Value> {
    let resp = client
        .get(url)
        .header("Accept", "application/json")
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    resp.json::<Value>().await.ok()
}

pub async fn detect_public_ipv6() -> Option<String> {
    let client = make_client(2500)?;
    for url in [
        "https://api6.ipify.org?format=json",
        "https://v6.ident.me/.json",
    ] {
        if let Some(v) = fetch_json(&client, url).await {
            let candidate = v
                .get("ip")
                .or_else(|| v.get("address"))
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .trim();
            if candidate.contains(':') {
                return Some(candidate.to_string());
            }
        }
    }
    None
}

fn parse_ipwho(d: &Value) -> Option<GeoLocationInfo> {
    if d.get("success").and_then(|x| x.as_bool()) == Some(false) {
        return None;
    }
    let ip = d.get("ip")?.as_str()?.to_string();
    let tz = d.get("timezone").unwrap_or(&Value::Null);
    let conn = d.get("connection").unwrap_or(&Value::Null);
    let iana = str_field(tz, "id", "UTC");
    let asn = conn
        .get("asn")
        .and_then(|x| x.as_u64())
        .map(|n| format!("AS{}", n))
        .unwrap_or_default();

    Some(GeoLocationInfo {
        ip,
        ipv6: None,
        country: str_field(d, "country", "Unknown"),
        country_code: str_field(d, "country_code", "US").to_uppercase(),
        region: str_field(d, "region", ""),
        city: str_field(d, "city", "Unknown"),
        latitude: num_field(d, "latitude"),
        longitude: num_field(d, "longitude"),
        windows_timezone: iana_to_windows_timezone(&iana).map(|s| s.to_string()),
        iana_timezone: iana,
        utc_offset: str_field(tz, "utc", "+00:00"),
        isp: str_field(conn, "isp", "Unknown"),
        org: str_field(conn, "org", ""),
        asn,
        provider: "ipwho.is".to_string(),
        fetched_at: chrono::Utc::now().to_rfc3339(),
    })
}

fn parse_realix(d: &Value) -> Option<GeoLocationInfo> {
    if d.get("ok").and_then(|x| x.as_bool()) != Some(true) {
        return None;
    }
    let result = d.get("result")?;
    let ip = result.get("ip")?.as_str()?.to_string();
    let geo = result.get("geo").unwrap_or(&Value::Null);
    let asn_obj = result.get("asn").unwrap_or(&Value::Null);
    let iana = str_field(geo, "timezone", "UTC");
    let asn = asn_obj
        .get("number")
        .and_then(|x| x.as_u64())
        .map(|n| format!("AS{}", n))
        .unwrap_or_default();
    let org = str_field(asn_obj, "organization", "Unknown");

    Some(GeoLocationInfo {
        ip,
        ipv6: None,
        country: str_field(geo, "country", "Unknown"),
        country_code: str_field(geo, "country_code", "US").to_uppercase(),
        region: str_field(geo, "region", ""),
        city: str_field(geo, "city", "Unknown"),
        latitude: num_field(geo, "latitude"),
        longitude: num_field(geo, "longitude"),
        windows_timezone: iana_to_windows_timezone(&iana).map(|s| s.to_string()),
        iana_timezone: iana,
        utc_offset: String::new(),
        isp: org.clone(),
        org,
        asn,
        provider: "ip.realix.pro".to_string(),
        fetched_at: chrono::Utc::now().to_rfc3339(),
    })
}

fn parse_ipapi(d: &Value) -> Option<GeoLocationInfo> {
    if d.get("error").and_then(|x| x.as_bool()) == Some(true) {
        return None;
    }
    let ip = d.get("ip")?.as_str()?.to_string();
    let iana = str_field(d, "timezone", "UTC");
    let org = str_field(d, "org", "Unknown");
    Some(GeoLocationInfo {
        ip,
        ipv6: None,
        country: str_field(d, "country_name", "Unknown"),
        country_code: str_field(d, "country_code", "US").to_uppercase(),
        region: str_field(d, "region", ""),
        city: str_field(d, "city", "Unknown"),
        latitude: num_field(d, "latitude"),
        longitude: num_field(d, "longitude"),
        windows_timezone: iana_to_windows_timezone(&iana).map(|s| s.to_string()),
        iana_timezone: iana,
        utc_offset: str_field(d, "utc_offset", "+0000"),
        isp: org.clone(),
        org,
        asn: str_field(d, "asn", ""),
        provider: "ipapi.co".to_string(),
        fetched_at: chrono::Utc::now().to_rfc3339(),
    })
}

fn parse_ip_api_com(d: &Value) -> Option<GeoLocationInfo> {
    if d.get("status").and_then(|x| x.as_str()) != Some("success") {
        return None;
    }
    let ip = d.get("query")?.as_str()?.to_string();
    let iana = str_field(d, "timezone", "UTC");
    let offset_sec = d.get("offset").and_then(|x| x.as_i64()).unwrap_or(0);
    let sign = if offset_sec >= 0 { '+' } else { '-' };
    let abs = offset_sec.unsigned_abs();
    let utc_offset = format!("{}{:02}:{:02}", sign, abs / 3600, (abs % 3600) / 60);

    Some(GeoLocationInfo {
        ip,
        ipv6: None,
        country: str_field(d, "country", "Unknown"),
        country_code: str_field(d, "countryCode", "US").to_uppercase(),
        region: str_field(d, "regionName", ""),
        city: str_field(d, "city", "Unknown"),
        latitude: num_field(d, "lat"),
        longitude: num_field(d, "lon"),
        windows_timezone: iana_to_windows_timezone(&iana).map(|s| s.to_string()),
        iana_timezone: iana,
        utc_offset,
        isp: str_field(d, "isp", "Unknown"),
        org: str_field(d, "org", ""),
        asn: str_field(d, "as", ""),
        provider: "ip-api.com".to_string(),
        fetched_at: chrono::Utc::now().to_rfc3339(),
    })
}

fn parse_freeipapi(d: &Value) -> Option<GeoLocationInfo> {
    let ip = d.get("ipAddress")?.as_str()?.to_string();
    let iana = d
        .get("timeZones")
        .and_then(|x| x.as_array())
        .and_then(|a| a.first())
        .and_then(|s| s.as_str())
        .unwrap_or("UTC")
        .to_string();
    let org = str_field(d, "asnOrganization", "Unknown");
    let asn = d
        .get("asn")
        .and_then(|x| x.as_str().map(|s| format!("AS{}", s)).or_else(|| x.as_u64().map(|n| format!("AS{}", n))))
        .unwrap_or_default();

    Some(GeoLocationInfo {
        ip,
        ipv6: None,
        country: str_field(d, "countryName", "Unknown"),
        country_code: str_field(d, "countryCode", "US").to_uppercase(),
        region: str_field(d, "regionName", ""),
        city: str_field(d, "cityName", "Unknown"),
        latitude: num_field(d, "latitude"),
        longitude: num_field(d, "longitude"),
        windows_timezone: iana_to_windows_timezone(&iana).map(|s| s.to_string()),
        iana_timezone: iana,
        utc_offset: String::new(),
        isp: org.clone(),
        org,
        asn,
        provider: "freeipapi.com".to_string(),
        fetched_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub async fn fetch_current_geo_ip() -> Option<GeoLocationInfo> {
    if let Some(info) = fetch_current_geo_ip_once().await {
        return Some(info);
    }
    // Retry once after 1.2s in case the VPN tunnel just finished switching routes
    tokio::time::sleep(Duration::from_millis(1200)).await;
    fetch_current_geo_ip_once().await
}

async fn fetch_current_geo_ip_once() -> Option<GeoLocationInfo> {
    let client = make_ipv4_client(4500)?;
    let ipv6_handle = tokio::spawn(detect_public_ipv6());

    type Parser = fn(&Value) -> Option<GeoLocationInfo>;
    let providers: &[(&str, Parser)] = &[
        ("https://ipwho.is/", parse_ipwho),
        ("https://ip.realix.pro/api/ip", parse_realix),
        ("https://ipapi.co/json/", parse_ipapi),
        (
            "http://ip-api.com/json/?fields=status,message,country,countryCode,regionName,city,lat,lon,timezone,offset,isp,org,as,query",
            parse_ip_api_com,
        ),
        ("https://freeipapi.com/api/json", parse_freeipapi),
    ];

    for (url, parser) in providers {
        if let Some(raw) = fetch_json(&client, url).await {
            if let Some(mut info) = parser(&raw) {
                info.ipv6 = ipv6_handle.await.ok().flatten();
                return Some(info);
            }
        }
    }

    let _ = ipv6_handle.await;
    None
}
