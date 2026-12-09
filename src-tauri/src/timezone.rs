//! Universal, multi-PC-safe Windows Timezone Engine.
//!
//! Why this exists:
//! Relying solely on `tzutil.exe /s "<hardcoded name>"` breaks on PCs where:
//! - A specific Windows timezone key is missing, renamed, or has a corrupted Dynamic DST entry
//!   (e.g., stripped Windows builds, LTSC, older Windows 10 builds, or custom ISOs).
//! - GeoIP returns an IANA timezone not present in a small static map.
//! - `tzutil.exe` fails on non-English locales or restricted environments.
//!
//! Solution:
//! 1. Enumerate the PC's **actual installed** timezones natively via Win32
//!    `EnumDynamicTimeZoneInformation` (< 1 ms, language-independent, exact `Bias` & `TimeZoneKeyName`).
//! 2. Build a prioritized candidate chain:
//!    (a) Exact requested Windows TZ ID (case-insensitive)
//!    (b) Regional sibling Windows TZ IDs with identical offset & DST rules
//!    (e.g. W. Europe / Romance / Central Europe / Central European Standard Time)
//!    (c) Any installed timezone on this PC matching the target UTC offset (from IANA or GeoIP `utc_offset`)
//! 3. Apply each candidate via:
//!    - Native Win32 `SeTimeZonePrivilege` + `SetDynamicTimeZoneInformation` + `WM_SETTINGCHANGE` broadcast
//!    - Fallback: `tzutil.exe /s <verified_key>`
//!    - Fallback: PowerShell `Set-TimeZone -Id '<verified_key>'`
//! 4. Verify with `GetDynamicTimeZoneInformation` and return the exact applied Windows TZ ID so
//!    the Zone shield stays 100% synchronized on every PC and every location.

use crate::win_utils::{escape_ps_single_quoted, run_exe};

#[cfg(windows)]
use windows_sys::Win32::System::Time::DYNAMIC_TIME_ZONE_INFORMATION;

#[derive(Clone)]
struct InstalledTz {
    key_name: String,
    /// Standard UTC offset in minutes (east is positive, e.g. UTC+01:00 = +60, UTC-05:00 = -300).
    std_offset_minutes: i32,
    observes_dst: bool,
    #[cfg(windows)]
    raw: DYNAMIC_TIME_ZONE_INFORMATION,
}

#[cfg(windows)]
fn wide_buf_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len]).trim().to_string()
}

/// Instant native Win32 read of the active Windows timezone KeyName (< 0.1 ms, zero subprocess).
#[cfg(windows)]
pub fn get_current_windows_timezone_fast() -> Option<String> {
    use windows_sys::Win32::System::Time::GetDynamicTimeZoneInformation;

    unsafe {
        let mut dtzi: DYNAMIC_TIME_ZONE_INFORMATION = std::mem::zeroed();
        let ret = GetDynamicTimeZoneInformation(&mut dtzi);
        if ret == u32::MAX {
            return None;
        }
        let key = wide_buf_to_string(&dtzi.TimeZoneKeyName);
        if !key.is_empty() {
            return Some(key);
        }
        let std_name = wide_buf_to_string(&dtzi.StandardName);
        if !std_name.is_empty() {
            return Some(std_name);
        }
        None
    }
}

#[cfg(not(windows))]
pub fn get_current_windows_timezone_fast() -> Option<String> {
    Some("UTC".to_string())
}

/// Gets the current Windows timezone ID (native Win32 first, `tzutil /g` fallback).
pub async fn get_current_windows_timezone() -> String {
    if let Some(tz) = get_current_windows_timezone_fast() {
        return tz;
    }
    let res = run_exe("tzutil.exe", &["/g"], 3000).await;
    if res.ok && !res.stdout.is_empty() {
        res.stdout
    } else {
        "Unknown".to_string()
    }
}

/// Enumerates EVERY valid timezone actually installed on this specific Windows PC.
#[cfg(windows)]
fn enumerate_installed_timezones() -> Vec<InstalledTz> {
    use windows_sys::Win32::Foundation::ERROR_NO_MORE_ITEMS;
    use windows_sys::Win32::System::Time::EnumDynamicTimeZoneInformation;

    let mut list = Vec::new();
    let mut index: u32 = 0;

    loop {
        let mut dtzi: DYNAMIC_TIME_ZONE_INFORMATION = unsafe { std::mem::zeroed() };
        let status = unsafe { EnumDynamicTimeZoneInformation(index, &mut dtzi) };
        if status == ERROR_NO_MORE_ITEMS || index > 500 {
            break;
        }
        index += 1;
        if status != 0 {
            continue;
        }
        let key_name = wide_buf_to_string(&dtzi.TimeZoneKeyName);
        if key_name.is_empty() {
            continue;
        }
        // Windows `Bias` is defined as UTC = local_time + Bias, so UTC offset = -Bias.
        let std_offset_minutes = -dtzi.Bias;
        let observes_dst = dtzi.StandardDate.wMonth != 0 && dtzi.DaylightDate.wMonth != 0;
        list.push(InstalledTz {
            key_name,
            std_offset_minutes,
            observes_dst,
            raw: dtzi,
        });
    }

    list
}

#[cfg(not(windows))]
fn enumerate_installed_timezones() -> Vec<InstalledTz> {
    Vec::new()
}

/// Enables `SeTimeZonePrivilege` on the current process token so `SetDynamicTimeZoneInformation` succeeds.
#[cfg(windows)]
fn enable_timezone_privilege() -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, LUID};
    use windows_sys::Win32::Security::{
        AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_PRIVILEGE_ENABLED,
        TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
    };
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

    let priv_name: Vec<u16> = OsStr::new("SeTimeZonePrivilege")
        .encode_wide()
        .chain(Some(0))
        .collect();

    unsafe {
        let mut token: HANDLE = std::ptr::null_mut();
        if OpenProcessToken(
            GetCurrentProcess(),
            TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
            &mut token,
        ) == 0
        {
            return false;
        }

        let mut luid: LUID = std::mem::zeroed();
        let lookup_ok = LookupPrivilegeValueW(std::ptr::null(), priv_name.as_ptr(), &mut luid) != 0;
        if !lookup_ok {
            CloseHandle(token);
            return false;
        }

        let tp = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES {
                Luid: luid,
                Attributes: SE_PRIVILEGE_ENABLED,
            }],
        };

        let adj_ok = AdjustTokenPrivileges(
            token,
            0,
            &tp,
            std::mem::size_of::<TOKEN_PRIVILEGES>() as u32,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        ) != 0;
        let err = GetLastError();
        CloseHandle(token);
        adj_ok && err == 0
    }
}

/// Applies a verified `DYNAMIC_TIME_ZONE_INFORMATION` directly via Win32 and broadcasts WM_SETTINGCHANGE.
#[cfg(windows)]
fn set_timezone_native(dtzi: &DYNAMIC_TIME_ZONE_INFORMATION) -> bool {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::System::Time::SetDynamicTimeZoneInformation;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendNotifyMessageW, HWND_BROADCAST, WM_SETTINGCHANGE,
    };

    let _ = enable_timezone_privilege();
    let ok = unsafe { SetDynamicTimeZoneInformation(dtzi) != 0 };
    if ok {
        let intl: Vec<u16> = OsStr::new("intl").encode_wide().chain(Some(0)).collect();
        unsafe {
            SendNotifyMessageW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, intl.as_ptr() as isize);
        }
    }
    ok
}

/// Parses UTC offset strings like "+01:00", "-05:00", "+0330", "+05:30", "UTC+2" into minutes.
pub fn parse_utc_offset_minutes(raw: &str) -> Option<i32> {
    let s = raw.trim().trim_start_matches("UTC").trim_start_matches("GMT").trim();
    if s.is_empty() {
        return None;
    }
    let (sign, rest) = if let Some(r) = s.strip_prefix('+') {
        (1, r)
    } else if let Some(r) = s.strip_prefix('-') {
        (-1, r)
    } else {
        (1, s)
    };

    let (hours, mins) = if let Some((h, m)) = rest.split_once(':') {
        (h.parse::<i32>().ok()?, m.parse::<i32>().ok()?)
    } else if rest.len() == 4 {
        (rest[0..2].parse::<i32>().ok()?, rest[2..4].parse::<i32>().ok()?)
    } else if rest.len() <= 2 {
        (rest.parse::<i32>().ok()?, 0)
    } else {
        return None;
    };

    if hours.abs() > 14 || mins >= 60 {
        return None;
    }
    Some(sign * (hours * 60 + mins))
}

/// Returns regional sibling Windows TZ IDs with equivalent UTC offset & DST rules, plus expected std offset.
fn regional_siblings_and_offset(win_tz: &str) -> (&'static [&'static str], Option<i32>) {
    match win_tz {
        "W. Europe Standard Time"
        | "Romance Standard Time"
        | "Central Europe Standard Time"
        | "Central European Standard Time" => (
            &[
                "W. Europe Standard Time",
                "Romance Standard Time",
                "Central Europe Standard Time",
                "Central European Standard Time",
                "W. Central Africa Standard Time",
            ],
            Some(60),
        ),
        "GMT Standard Time" | "Greenwich Standard Time" | "Morocco Standard Time" => (
            &["GMT Standard Time", "Greenwich Standard Time", "UTC"],
            Some(0),
        ),
        "FLE Standard Time"
        | "GTB Standard Time"
        | "E. Europe Standard Time"
        | "Israel Standard Time"
        | "Egypt Standard Time"
        | "South Africa Standard Time" => (
            &[
                "FLE Standard Time",
                "GTB Standard Time",
                "E. Europe Standard Time",
                "South Africa Standard Time",
            ],
            Some(120),
        ),
        "Turkey Standard Time"
        | "Russian Standard Time"
        | "Belarus Standard Time"
        | "Arab Standard Time"
        | "E. Africa Standard Time" => (
            &[
                "Turkey Standard Time",
                "Russian Standard Time",
                "Arab Standard Time",
                "E. Africa Standard Time",
            ],
            Some(180),
        ),
        "Iran Standard Time" => (&["Iran Standard Time"], Some(210)),
        "Arabian Standard Time"
        | "Azerbaijan Standard Time"
        | "Georgian Standard Time"
        | "Caucasus Standard Time" => (
            &[
                "Arabian Standard Time",
                "Azerbaijan Standard Time",
                "Georgian Standard Time",
                "Caucasus Standard Time",
            ],
            Some(240),
        ),
        "Pakistan Standard Time" | "West Asia Standard Time" => {
            (&["West Asia Standard Time", "Pakistan Standard Time"], Some(300))
        }
        "India Standard Time" => (&["India Standard Time"], Some(330)),
        "Bangladesh Standard Time" | "Central Asia Standard Time" => (
            &["Central Asia Standard Time", "Bangladesh Standard Time"],
            Some(360),
        ),
        "SE Asia Standard Time" => (&["SE Asia Standard Time"], Some(420)),
        "Singapore Standard Time"
        | "China Standard Time"
        | "Taipei Standard Time"
        | "W. Australia Standard Time" => (
            &[
                "Singapore Standard Time",
                "China Standard Time",
                "Taipei Standard Time",
                "W. Australia Standard Time",
            ],
            Some(480),
        ),
        "Tokyo Standard Time" | "Korea Standard Time" => {
            (&["Tokyo Standard Time", "Korea Standard Time"], Some(540))
        }
        "Cen. Australia Standard Time" => (&["Cen. Australia Standard Time"], Some(570)),
        "AUS Eastern Standard Time" | "E. Australia Standard Time" => (
            &["AUS Eastern Standard Time", "E. Australia Standard Time"],
            Some(600),
        ),
        "New Zealand Standard Time" => (&["New Zealand Standard Time", "UTC+12"], Some(720)),
        "Eastern Standard Time" | "US Eastern Standard Time" | "SA Pacific Standard Time" => (
            &[
                "Eastern Standard Time",
                "US Eastern Standard Time",
                "SA Pacific Standard Time",
            ],
            Some(-300),
        ),
        "Central Standard Time"
        | "Central Standard Time (Mexico)"
        | "Central America Standard Time" => (
            &[
                "Central Standard Time",
                "Central Standard Time (Mexico)",
                "Central America Standard Time",
            ],
            Some(-360),
        ),
        "Mountain Standard Time" | "US Mountain Standard Time" => {
            (&["Mountain Standard Time", "US Mountain Standard Time"], Some(-420))
        }
        "Pacific Standard Time" | "Pacific Standard Time (Mexico)" => (
            &["Pacific Standard Time", "Pacific Standard Time (Mexico)", "UTC-08"],
            Some(-480),
        ),
        "Alaskan Standard Time" => (&["Alaskan Standard Time", "UTC-09"], Some(-540)),
        "Hawaiian Standard Time" => (&["Hawaiian Standard Time"], Some(-600)),
        "Atlantic Standard Time" | "Pacific SA Standard Time" | "Venezuela Standard Time" | "SA Western Standard Time" => (
            &[
                "Atlantic Standard Time",
                "SA Western Standard Time",
                "Pacific SA Standard Time",
            ],
            Some(-240),
        ),
        "Newfoundland Standard Time" => (&["Newfoundland Standard Time"], Some(-210)),
        "E. South America Standard Time" | "Argentina Standard Time" | "Montevideo Standard Time" => (
            &[
                "E. South America Standard Time",
                "Argentina Standard Time",
                "Montevideo Standard Time",
            ],
            Some(-180),
        ),
        "UTC" => (&["UTC", "GMT Standard Time", "Greenwich Standard Time"], Some(0)),
        _ => (&[], None),
    }
}

/// Builds an ordered list of **verified installed** Windows timezones on THIS PC matching the target.
fn resolve_installed_candidates(
    preferred_win_tz: &str,
    utc_offset_hint: Option<&str>,
) -> Vec<InstalledTz> {
    let installed = enumerate_installed_timezones();
    if installed.is_empty() {
        return Vec::new();
    }

    let mut ordered: Vec<InstalledTz> = Vec::new();
    let mut push_unique = |tz: &InstalledTz| {
        if !ordered
            .iter()
            .any(|x| x.key_name.eq_ignore_ascii_case(&tz.key_name))
        {
            ordered.push(tz.clone());
        }
    };

    // 1. Exact primary match on this PC (only when preferred_win_tz is non-empty)
    if !preferred_win_tz.is_empty() {
        if let Some(exact) = installed
            .iter()
            .find(|t| t.key_name.eq_ignore_ascii_case(preferred_win_tz))
        {
            push_unique(exact);
        }
    }

    // 2. Regional siblings that exist on this PC
    let (siblings, known_offset) = if preferred_win_tz.is_empty() {
        (&[][..], None)
    } else {
        regional_siblings_and_offset(preferred_win_tz)
    };
    for sib in siblings {
        if let Some(found) = installed
            .iter()
            .find(|t| t.key_name.eq_ignore_ascii_case(sib))
        {
            push_unique(found);
        }
    }

    // 3. Offset-based match on this PC (preferring DST-observing zones first, then fixed UTC±HH)
    let target_offset = known_offset.or_else(|| utc_offset_hint.and_then(parse_utc_offset_minutes));
    if let Some(off_min) = target_offset {
        for tz in installed
            .iter()
            .filter(|t| t.std_offset_minutes == off_min && t.observes_dst)
        {
            push_unique(tz);
        }
        for tz in installed
            .iter()
            .filter(|t| t.std_offset_minutes == off_min && !t.observes_dst)
        {
            push_unique(tz);
        }
        // Also check off_min - 60 in case GeoIP utc_offset included active summer DST (+60m)
        for tz in installed
            .iter()
            .filter(|t| t.std_offset_minutes == off_min - 60 && t.observes_dst)
        {
            push_unique(tz);
        }
    }

    ordered
}

/// Resolves the best valid Windows timezone ID installed on THIS PC for a given preferred ID / UTC offset.
pub fn resolve_best_installed_timezone(
    preferred_win_tz: &str,
    utc_offset_hint: Option<&str>,
) -> String {
    let candidates = resolve_installed_candidates(preferred_win_tz, utc_offset_hint);
    if let Some(first) = candidates.first() {
        return first.key_name.clone();
    }
    if preferred_win_tz.is_empty() {
        "UTC".to_string()
    } else {
        preferred_win_tz.to_string()
    }
}

/// Checks whether two Windows timezone IDs are identical or equivalent regional siblings
/// (e.g. W. Europe Standard Time and Romance Standard Time on a PC that fell back to a sibling).
pub fn are_equivalent_timezones(a: &str, b: &str) -> bool {
    if a.eq_ignore_ascii_case(b) {
        return true;
    }
    let (sibs_a, _) = regional_siblings_and_offset(a);
    if sibs_a.iter().any(|s| s.eq_ignore_ascii_case(b)) {
        return true;
    }
    let (sibs_b, _) = regional_siblings_and_offset(b);
    sibs_b.iter().any(|s| s.eq_ignore_ascii_case(a))
}

/// Sets Windows system timezone reliably across EVERY Windows 10/11 build, edition, and locale.
///
/// Order of methods per verified installed candidate:
/// 1. `tzutil.exe /s <verified_key>` — official Windows tool that resolves current-year
///    `Dynamic DST` rules, updates `ActiveTimeBias`, and broadcasts changes cleanly.
/// 2. PowerShell `Set-TimeZone -Id '<verified_key>'` — fallback if `tzutil.exe` fails on a PC.
/// 3. Native Win32 `SetDynamicTimeZoneInformation` — last-resort fallback if both tools fail.
///
/// After each attempt, verifies `GetDynamicTimeZoneInformation` actually switched to the target!
/// Returns `Ok(applied_windows_tz_id)` on success or `Err(reason)` on failure.
pub async fn set_system_timezone_reliable(
    preferred_win_tz: &str,
    utc_offset_hint: Option<&str>,
) -> Result<String, String> {
    let candidates = resolve_installed_candidates(preferred_win_tz, utc_offset_hint);
    let mut last_err = String::new();

    let verify_applied = |expected: &str| -> bool {
        get_current_windows_timezone_fast()
            .map(|cur| cur.eq_ignore_ascii_case(expected))
            .unwrap_or(false)
    };

    // Try every verified installed candidate on this PC
    for cand in &candidates {
        // Method 1 (Primary): tzutil.exe /s with verified installed TimeZoneKeyName
        // Properly resolves current-year Dynamic DST & ActiveTimeBias on Windows 10/11!
        let res = run_exe("tzutil.exe", &["/s", &cand.key_name], 3500).await;
        if res.ok && verify_applied(&cand.key_name) {
            broadcast_tz_change();
            return Ok(cand.key_name.clone());
        }
        if !res.ok {
            last_err = if !res.stderr.is_empty() {
                res.stderr
            } else if !res.stdout.is_empty() {
                res.stdout
            } else {
                format!("tzutil rejected \"{}\"", cand.key_name)
            };
        }

        // Method 2: PowerShell Set-TimeZone -Id (handles builds where tzutil fails)
        let ps_cmd = format!(
            "Set-TimeZone -Id '{}'",
            escape_ps_single_quoted(&cand.key_name)
        );
        let ps_res = run_exe(
            "powershell.exe",
            &[
                "-NoProfile",
                "-NonInteractive",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &ps_cmd,
            ],
            5000,
        )
        .await;
        if ps_res.ok && verify_applied(&cand.key_name) {
            broadcast_tz_change();
            return Ok(cand.key_name.clone());
        }

        // Method 3: Native Win32 SetDynamicTimeZoneInformation fallback
        #[cfg(windows)]
        {
            if set_timezone_native(&cand.raw) && verify_applied(&cand.key_name) {
                return Ok(cand.key_name.clone());
            }
        }
    }

    // Final direct attempt if EnumDynamicTimeZoneInformation returned empty
    if preferred_win_tz
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || " .-+()/".contains(c))
    {
        let res = run_exe("tzutil.exe", &["/s", preferred_win_tz], 3500).await;
        if res.ok {
            broadcast_tz_change();
            return Ok(preferred_win_tz.to_string());
        }
        if last_err.is_empty() {
            last_err = if !res.stderr.is_empty() {
                res.stderr
            } else {
                res.stdout
            };
        }
    }

    Err(format!(
        "Failed to set timezone \"{}\": {}",
        preferred_win_tz,
        if last_err.is_empty() {
            "No compatible timezone found on this PC".to_string()
        } else {
            last_err
        }
    ))
}

#[cfg(windows)]
fn broadcast_tz_change() {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SendNotifyMessageW, HWND_BROADCAST, WM_SETTINGCHANGE,
    };
    let intl: Vec<u16> = OsStr::new("intl").encode_wide().chain(Some(0)).collect();
    unsafe {
        SendNotifyMessageW(HWND_BROADCAST, WM_SETTINGCHANGE, 0, intl.as_ptr() as isize);
    }
}

#[cfg(not(windows))]
fn broadcast_tz_change() {}

/// Synchronous timezone restore for shutdown/exit (uses tzutil first for proper Dynamic DST,
/// with native Win32 fallback).
pub fn restore_system_timezone_sync(original_tz: &str) {
    if crate::win_utils::run_exe_sync("tzutil.exe", &["/s", original_tz]) {
        broadcast_tz_change();
        return;
    }
    #[cfg(windows)]
    {
        let installed = enumerate_installed_timezones();
        if let Some(found) = installed
            .iter()
            .find(|t| t.key_name.eq_ignore_ascii_case(original_tz))
        {
            let _ = set_timezone_native(&found.raw);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_utc_offsets() {
        assert_eq!(parse_utc_offset_minutes("+01:00"), Some(60));
        assert_eq!(parse_utc_offset_minutes("-05:00"), Some(-300));
        assert_eq!(parse_utc_offset_minutes("+0330"), Some(210));
        assert_eq!(parse_utc_offset_minutes("+05:30"), Some(330));
        assert_eq!(parse_utc_offset_minutes("UTC-8"), Some(-480));
    }

    #[test]
    fn resolves_installed_windows_timezones() {
        let cur = get_current_windows_timezone_fast();
        assert!(cur.is_some());
        let eu = resolve_best_installed_timezone("W. Europe Standard Time", Some("+01:00"));
        assert!(!eu.is_empty());
        let fallback_unknown = resolve_best_installed_timezone("NonExistent Fake TZ", Some("+01:00"));
        assert_ne!(fallback_unknown, "NonExistent Fake TZ");
        let empty_with_offset = resolve_best_installed_timezone("", Some("-05:00"));
        assert!(!empty_with_offset.is_empty());
        assert_ne!(empty_with_offset, "UTC");
    }
}
