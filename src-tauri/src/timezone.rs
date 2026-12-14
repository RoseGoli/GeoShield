//! Unbreakable, multi-PC-safe Windows Timezone Engine.
//!
//! Solves `TZUTIL: Invalid time zone ...` across EVERY Windows 10/11 build, stripped ISO,
//! non-English locale, or corrupted Time Zones registry:
//!
//! 1. Discovers valid timezones on THIS PC from THREE independent sources:
//!    (a) Live `tzutil.exe /l` output (the exact list of IDs `tzutil.exe` accepts + `(UTC±HH:MM)` offsets)
//!    (b) Direct `winreg` read of `HKLM\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Time Zones`
//!    (c) Win32 `EnumDynamicTimeZoneInformation`
//! 2. Builds a prioritized candidate list:
//!    exact ID -> regional siblings -> any installed ID on this PC at the exact UTC offset.
//! 3. Applies each candidate via:
//!    - `%SystemRoot%\System32\tzutil.exe /s <id>` (resolves current-year Dynamic DST & ActiveTimeBias)
//!    - PowerShell `Set-TimeZone -Id '<id>'`
//!    - Win32 `SetDynamicTimeZoneInformation` (if raw struct available)
//! 4. **Guaranteed Kernel Fallback:** If ALL named registry timezones fail on a heavily stripped
//!    or broken Windows installation, calls Win32 `SetTimeZoneInformation` directly with a
//!    synthesized `TIME_ZONE_INFORMATION` for the exact UTC offset (`Bias = -offset_minutes`) —
//!    zero dependency on `HKLM\...\Time Zones`!

#[cfg(windows)]
use crate::win_utils::escape_ps_single_quoted;
use crate::win_utils::run_exe;

#[cfg(windows)]
use windows_sys::Win32::System::Time::{DYNAMIC_TIME_ZONE_INFORMATION, TIME_ZONE_INFORMATION};

#[derive(Clone)]
struct InstalledTz {
    key_name: String,
    /// Standard UTC offset in minutes (east positive: UTC+01:00 = +60, UTC-05:00 = -300).
    std_offset_minutes: i32,
    observes_dst: bool,
    from_tzutil_list: bool,
    #[cfg(windows)]
    raw: Option<DYNAMIC_TIME_ZONE_INFORMATION>,
}

#[cfg(windows)]
fn tzutil_exe_path() -> String {
    if let Ok(root) = std::env::var("SystemRoot") {
        let p = std::path::PathBuf::from(root)
            .join("System32")
            .join("tzutil.exe");
        if p.exists() {
            return p.to_string_lossy().to_string();
        }
    }
    "tzutil.exe".to_string()
}

#[cfg(windows)]
fn wide_buf_to_string(buf: &[u16]) -> String {
    let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..len]).trim().to_string()
}

#[cfg(windows)]
fn copy_str_to_wide128(s: &str) -> [u16; 128] {
    let mut out = [0u16; 128];
    for (i, ch) in s.encode_utf16().take(127).enumerate() {
        out[i] = ch;
    }
    out
}

/// Instant native Win32 read of the active Windows timezone KeyName (< 0.1 ms).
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

/// Reads the active IANA timezone on Linux from `/etc/timezone` or `/etc/localtime` symlink.
#[cfg(not(windows))]
pub fn get_current_windows_timezone_fast() -> Option<String> {
    if let Ok(link) = std::fs::read_link("/etc/localtime") {
        let s = link.to_string_lossy();
        if let Some((_, after)) = s.split_once("zoneinfo/") {
            let trimmed = after.trim().trim_start_matches("posix/").trim_start_matches("right/");
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }
    if let Ok(content) = std::fs::read_to_string("/etc/timezone") {
        let trimmed = content.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }
    None
}

/// Returns the active Windows standard UTC offset in minutes (e.g. +60 for UTC+01:00, -300 for UTC-05:00).
#[cfg(windows)]
pub fn get_current_utc_offset_minutes() -> Option<i32> {
    use windows_sys::Win32::System::Time::GetTimeZoneInformation;

    unsafe {
        let mut tzi: TIME_ZONE_INFORMATION = std::mem::zeroed();
        let ret = GetTimeZoneInformation(&mut tzi);
        if ret == u32::MAX {
            return None;
        }
        Some(-tzi.Bias)
    }
}

#[cfg(not(windows))]
pub fn get_current_utc_offset_minutes() -> Option<i32> {
    None
}

/// Gets the current system timezone ID (Windows TZ ID on Windows, IANA TZ ID on Linux).
#[cfg(windows)]
pub async fn get_current_windows_timezone() -> String {
    if let Some(tz) = get_current_windows_timezone_fast() {
        return tz;
    }
    let tzutil = tzutil_exe_path();
    let res = run_exe(&tzutil, &["/g"], 3000).await;
    if res.ok && !res.stdout.is_empty() {
        res.stdout
    } else {
        "Unknown".to_string()
    }
}

#[cfg(target_os = "linux")]
pub async fn get_current_windows_timezone() -> String {
    let res = run_exe("timedatectl", &["show", "-p", "Timezone", "--value"], 2500).await;
    if res.ok && !res.stdout.is_empty() {
        return res.stdout;
    }
    get_current_windows_timezone_fast().unwrap_or_else(|| "UTC".to_string())
}

#[cfg(target_os = "macos")]
pub async fn get_current_windows_timezone() -> String {
    if let Some(tz) = get_current_windows_timezone_fast() {
        return tz;
    }
    let res = run_exe("systemsetup", &["-gettimezone"], 2500).await;
    if res.ok && !res.stdout.is_empty() {
        if let Some((_, tz)) = res.stdout.split_once(':') {
            let clean = tz.trim();
            if !clean.is_empty() {
                return clean.to_string();
            }
        }
    }
    "UTC".to_string()
}

/// Parses UTC offset strings like "+01:00", "-05:00", "+0330", "+05:30", "UTC+2", "(UTC+01:00) Berlin" into minutes.
pub fn parse_utc_offset_minutes(raw: &str) -> Option<i32> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }

    // Handle display headers like "(UTC+01:00) Amsterdam, Berlin..." or "(UTC) Coordinated Universal Time"
    if let Some(open) = trimmed.find("(UTC") {
        let after = &trimmed[open + 4..];
        if let Some(close) = after.find(')') {
            let inside = after[..close].trim();
            if inside.is_empty() {
                return Some(0);
            }
            return parse_utc_offset_minutes(inside);
        }
    }

    let s = trimmed
        .trim_start_matches("UTC")
        .trim_start_matches("GMT")
        .trim();
    if s.is_empty() {
        return Some(0);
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

/// Source 1: Enumerate via Win32 `EnumDynamicTimeZoneInformation`.
#[cfg(windows)]
fn enumerate_via_win32() -> Vec<InstalledTz> {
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
        let std_offset_minutes = -dtzi.Bias;
        let observes_dst = dtzi.StandardDate.wMonth != 0 && dtzi.DaylightDate.wMonth != 0;
        list.push(InstalledTz {
            key_name,
            std_offset_minutes,
            observes_dst,
            from_tzutil_list: false,
            raw: Some(dtzi),
        });
    }

    list
}

#[cfg(windows)]
fn enumerate_via_registry() -> Vec<InstalledTz> {
    use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};

    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let Ok(tz_root) = hklm.open_subkey("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\Time Zones")
    else {
        return Vec::new();
    };

    let mut list = Vec::new();
    for sub_name in tz_root.enum_keys().flatten() {
        let Ok(sub) = tz_root.open_subkey(&sub_name) else {
            continue;
        };
        let Ok(tzi_val) = sub.get_raw_value("TZI") else {
            continue;
        };
        if tzi_val.bytes.len() < 44 {
            continue;
        }
        let bias = i32::from_le_bytes([
            tzi_val.bytes[0],
            tzi_val.bytes[1],
            tzi_val.bytes[2],
            tzi_val.bytes[3],
        ]);
        // REG_TZI_FORMAT: Bias (0..4), StandardBias (4..8), DaylightBias (8..12),
        // StandardDate SYSTEMTIME (12..28, wMonth at 14..16), DaylightDate (28..44, wMonth at 30..32)
        let std_month = u16::from_le_bytes([tzi_val.bytes[14], tzi_val.bytes[15]]);
        let dlt_month = u16::from_le_bytes([tzi_val.bytes[30], tzi_val.bytes[31]]);
        list.push(InstalledTz {
            key_name: sub_name,
            std_offset_minutes: -bias,
            observes_dst: std_month != 0 && dlt_month != 0,
            from_tzutil_list: false,
            raw: None,
        });
    }
    list
}

/// Source 3: Parse live `tzutil.exe /l` output — gives the EXACT list of timezone IDs
/// that `tzutil.exe` itself considers valid on THIS PC, with `(UTC±HH:MM)` offsets.
#[cfg(any(windows, test))]
fn parse_tzutil_list_output(stdout: &str) -> Vec<InstalledTz> {
    let mut list = Vec::new();
    let mut pending_offset: Option<i32> = None;

    for raw_line in stdout.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            pending_offset = None;
            continue;
        }
        if line.starts_with('(') {
            pending_offset = parse_utc_offset_minutes(line);
        } else if let Some(off) = pending_offset.take() {
            list.push(InstalledTz {
                key_name: line.to_string(),
                std_offset_minutes: off,
                observes_dst: !line.starts_with("UTC"),
                from_tzutil_list: true,
                #[cfg(windows)]
                raw: None,
            });
        }
    }
    list
}

#[cfg(windows)]
async fn enumerate_all_installed_timezones() -> Vec<InstalledTz> {
    let tzutil = tzutil_exe_path();
    let tzutil_out = run_exe(&tzutil, &["/l"], 3500).await;
    let from_tzutil = if tzutil_out.ok && !tzutil_out.stdout.is_empty() {
        parse_tzutil_list_output(&tzutil_out.stdout)
    } else {
        Vec::new()
    };

    let from_win32 = enumerate_via_win32();
    let from_reg = enumerate_via_registry();

    // Merge all three sources, prioritizing entries confirmed by live `tzutil /l`
    // while attaching any Win32 `raw` struct for native fallback.
    let mut merged: Vec<InstalledTz> = Vec::new();

    for mut entry in from_tzutil {
        #[cfg(windows)]
        if let Some(w) = from_win32
            .iter()
            .find(|x| x.key_name.eq_ignore_ascii_case(&entry.key_name))
        {
            entry.raw = w.raw;
            entry.observes_dst = w.observes_dst;
            entry.std_offset_minutes = w.std_offset_minutes;
        }
        if !merged
            .iter()
            .any(|x| x.key_name.eq_ignore_ascii_case(&entry.key_name))
        {
            merged.push(entry);
        }
    }

    for entry in from_win32.into_iter().chain(from_reg) {
        if !merged
            .iter()
            .any(|x| x.key_name.eq_ignore_ascii_case(&entry.key_name))
        {
            merged.push(entry);
        }
    }

    merged
}

#[cfg(windows)]
fn enumerate_installed_sync() -> Vec<InstalledTz> {
    let mut merged = enumerate_via_win32();
    for entry in enumerate_via_registry() {
        if !merged
            .iter()
            .any(|x| x.key_name.eq_ignore_ascii_case(&entry.key_name))
        {
            merged.push(entry);
        }
    }
    merged
}

#[cfg(not(windows))]
fn enumerate_installed_sync() -> Vec<InstalledTz> {
    crate::geo_data::WINDOWS_TZ_STD_OFFSETS
        .iter()
        .map(|&(name, off)| InstalledTz {
            key_name: name.to_string(),
            std_offset_minutes: off,
            observes_dst: !name.starts_with("UTC"),
            from_tzutil_list: true,
        })
        .collect()
}

/// Enables `SeTimeZonePrivilege` on the current process token.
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

#[cfg(windows)]
fn set_timezone_native_dynamic(dtzi: &DYNAMIC_TIME_ZONE_INFORMATION) -> bool {
    use windows_sys::Win32::System::Time::SetDynamicTimeZoneInformation;

    let _ = enable_timezone_privilege();
    let ok = unsafe { SetDynamicTimeZoneInformation(dtzi) != 0 };
    if ok {
        broadcast_tz_change();
    }
    ok
}

/// Nuclear fallback: sets Windows's UTC offset AND preserves `TimeZoneKeyName` via
/// `SetDynamicTimeZoneInformation` (so Chrome/Edge/Windows map `Europe/Berlin` properly
/// instead of falling back to alphabetical `Africa/Casablanca` / Morocco!).
/// Falls back to classic `SetTimeZoneInformation` only if `SetDynamicTimeZoneInformation` fails.
#[cfg(windows)]
fn set_timezone_native_offset_fallback(tz_key_name: &str, offset_minutes: i32) -> bool {
    use windows_sys::Win32::System::Time::{
        SetDynamicTimeZoneInformation, SetTimeZoneInformation,
    };

    let _ = enable_timezone_privilege();
    let mut std_buf = [0u16; 32];
    for (i, ch) in tz_key_name.encode_utf16().take(31).enumerate() {
        std_buf[i] = ch;
    }
    let key_buf = copy_str_to_wide128(tz_key_name);

    let mut dtzi: DYNAMIC_TIME_ZONE_INFORMATION = unsafe { std::mem::zeroed() };
    dtzi.Bias = -offset_minutes;
    dtzi.StandardName = std_buf;
    dtzi.DaylightName = std_buf;
    dtzi.StandardBias = 0;
    dtzi.DaylightBias = 0;
    dtzi.TimeZoneKeyName = key_buf;
    dtzi.DynamicDaylightTimeDisabled = 1;

    if unsafe { SetDynamicTimeZoneInformation(&dtzi) != 0 } {
        broadcast_tz_change();
        return true;
    }

    let mut tzi: TIME_ZONE_INFORMATION = unsafe { std::mem::zeroed() };
    tzi.Bias = -offset_minutes;
    tzi.StandardName = std_buf;
    tzi.DaylightName = std_buf;
    tzi.StandardBias = 0;
    tzi.DaylightBias = 0;

    let ok = unsafe { SetTimeZoneInformation(&tzi) != 0 };
    if ok {
        broadcast_tz_change();
    }
    ok
}

/// Strictly same-region sibling Windows TZ IDs + expected standard UTC offset (minutes, east positive).
/// NEVER mixes different continents (e.g., never maps Europe to Morocco/Africa or US to South America!).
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
            ],
            Some(60),
        ),
        "W. Central Africa Standard Time" => (&["W. Central Africa Standard Time"], Some(60)),
        "Morocco Standard Time" => (&["Morocco Standard Time"], Some(0)),
        "GMT Standard Time" | "Greenwich Standard Time" => (
            &["GMT Standard Time", "Greenwich Standard Time", "UTC"],
            Some(0),
        ),
        "FLE Standard Time" | "GTB Standard Time" | "E. Europe Standard Time" => (
            &[
                "FLE Standard Time",
                "GTB Standard Time",
                "E. Europe Standard Time",
            ],
            Some(120),
        ),
        "Israel Standard Time" => (&["Israel Standard Time"], Some(120)),
        "Egypt Standard Time" | "South Africa Standard Time" => (
            &["South Africa Standard Time", "Egypt Standard Time"],
            Some(120),
        ),
        "Turkey Standard Time" | "Russian Standard Time" | "Belarus Standard Time" => (
            &[
                "Turkey Standard Time",
                "Russian Standard Time",
                "Belarus Standard Time",
            ],
            Some(180),
        ),
        "Arab Standard Time" => (&["Arab Standard Time"], Some(180)),
        "E. Africa Standard Time" => (&["E. Africa Standard Time"], Some(180)),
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
        "Singapore Standard Time" | "China Standard Time" | "Taipei Standard Time" => (
            &[
                "Singapore Standard Time",
                "China Standard Time",
                "Taipei Standard Time",
            ],
            Some(480),
        ),
        "W. Australia Standard Time" => (&["W. Australia Standard Time"], Some(480)),
        "Tokyo Standard Time" | "Korea Standard Time" => {
            (&["Tokyo Standard Time", "Korea Standard Time"], Some(540))
        }
        "Cen. Australia Standard Time" => (&["Cen. Australia Standard Time"], Some(570)),
        "AUS Eastern Standard Time" | "E. Australia Standard Time" => (
            &["AUS Eastern Standard Time", "E. Australia Standard Time"],
            Some(600),
        ),
        "New Zealand Standard Time" => (&["New Zealand Standard Time", "UTC+12"], Some(720)),
        "Eastern Standard Time" | "US Eastern Standard Time" => (
            &["Eastern Standard Time", "US Eastern Standard Time"],
            Some(-300),
        ),
        "SA Pacific Standard Time" => (&["SA Pacific Standard Time"], Some(-300)),
        "Central Standard Time" | "Central Standard Time (Mexico)" => (
            &["Central Standard Time", "Central Standard Time (Mexico)"],
            Some(-360),
        ),
        "Central America Standard Time" => (&["Central America Standard Time"], Some(-360)),
        "Mountain Standard Time" | "US Mountain Standard Time" => {
            (&["Mountain Standard Time", "US Mountain Standard Time"], Some(-420))
        }
        "Pacific Standard Time" | "Pacific Standard Time (Mexico)" => (
            &["Pacific Standard Time", "Pacific Standard Time (Mexico)", "UTC-08"],
            Some(-480),
        ),
        "Alaskan Standard Time" => (&["Alaskan Standard Time", "UTC-09"], Some(-540)),
        "Hawaiian Standard Time" => (&["Hawaiian Standard Time"], Some(-600)),
        "Atlantic Standard Time" => (&["Atlantic Standard Time"], Some(-240)),
        "Pacific SA Standard Time" | "Venezuela Standard Time" | "SA Western Standard Time" => (
            &[
                "SA Western Standard Time",
                "Pacific SA Standard Time",
                "Venezuela Standard Time",
            ],
            Some(-240),
        ),
        "Newfoundland Standard Time" => (&["Newfoundland Standard Time"], Some(-210)),
        "E. South America Standard Time"
        | "Argentina Standard Time"
        | "Montevideo Standard Time" => (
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TzRegion {
    Europe,
    Africa,
    MiddleEast,
    Asia,
    Oceania,
    NorthAmerica,
    SouthAmerica,
    Neutral,
    Unknown,
}

/// Classifies all 144 official Windows Timezone IDs into strict geographic regions so
/// offset-based fallbacks on stripped Windows builds NEVER cross-contaminate continents.
fn tz_region(win_tz: &str) -> TzRegion {
    match win_tz {
        "Cape Verde Standard Time"
        | "E. Africa Standard Time"
        | "Egypt Standard Time"
        | "Libya Standard Time"
        | "Mauritius Standard Time"
        | "Morocco Standard Time"
        | "Namibia Standard Time"
        | "Sao Tome Standard Time"
        | "South Africa Standard Time"
        | "South Sudan Standard Time"
        | "Sudan Standard Time"
        | "W. Central Africa Standard Time" => TzRegion::Africa,

        "Azores Standard Time"
        | "Astrakhan Standard Time"
        | "Belarus Standard Time"
        | "Central Europe Standard Time"
        | "Central European Standard Time"
        | "E. Europe Standard Time"
        | "FLE Standard Time"
        | "GMT Standard Time"
        | "Greenwich Standard Time"
        | "GTB Standard Time"
        | "Kaliningrad Standard Time"
        | "Romance Standard Time"
        | "Russia Time Zone 3"
        | "Russian Standard Time"
        | "Saratov Standard Time"
        | "Turkey Standard Time"
        | "Volgograd Standard Time"
        | "W. Europe Standard Time" => TzRegion::Europe,

        "Arab Standard Time"
        | "Arabian Standard Time"
        | "Arabic Standard Time"
        | "Azerbaijan Standard Time"
        | "Caucasus Standard Time"
        | "Georgian Standard Time"
        | "Iran Standard Time"
        | "Israel Standard Time"
        | "Jordan Standard Time"
        | "Middle East Standard Time"
        | "Syria Standard Time"
        | "West Bank Standard Time" => TzRegion::MiddleEast,

        "Afghanistan Standard Time"
        | "Altai Standard Time"
        | "Bangladesh Standard Time"
        | "Central Asia Standard Time"
        | "China Standard Time"
        | "Ekaterinburg Standard Time"
        | "India Standard Time"
        | "Kamchatka Standard Time"
        | "Korea Standard Time"
        | "Magadan Standard Time"
        | "Myanmar Standard Time"
        | "N. Central Asia Standard Time"
        | "Nepal Standard Time"
        | "North Asia East Standard Time"
        | "North Asia Standard Time"
        | "North Korea Standard Time"
        | "Omsk Standard Time"
        | "Pakistan Standard Time"
        | "Qyzylorda Standard Time"
        | "Russia Time Zone 10"
        | "Russia Time Zone 11"
        | "Sakhalin Standard Time"
        | "SE Asia Standard Time"
        | "Singapore Standard Time"
        | "Sri Lanka Standard Time"
        | "Taipei Standard Time"
        | "Tokyo Standard Time"
        | "Tomsk Standard Time"
        | "Transbaikal Standard Time"
        | "Ulaanbaatar Standard Time"
        | "Vladivostok Standard Time"
        | "W. Mongolia Standard Time"
        | "West Asia Standard Time"
        | "Yakutsk Standard Time" => TzRegion::Asia,

        "AUS Central Standard Time"
        | "Aus Central W. Standard Time"
        | "AUS Eastern Standard Time"
        | "Bougainville Standard Time"
        | "Cen. Australia Standard Time"
        | "Central Pacific Standard Time"
        | "Chatham Islands Standard Time"
        | "Dateline Standard Time"
        | "E. Australia Standard Time"
        | "Fiji Standard Time"
        | "Hawaiian Standard Time"
        | "Line Islands Standard Time"
        | "Lord Howe Standard Time"
        | "Marquesas Standard Time"
        | "New Zealand Standard Time"
        | "Norfolk Standard Time"
        | "Samoa Standard Time"
        | "Tasmania Standard Time"
        | "Tonga Standard Time"
        | "W. Australia Standard Time"
        | "West Pacific Standard Time" => TzRegion::Oceania,

        "Alaskan Standard Time"
        | "Alberta Standard Time"
        | "Aleutian Standard Time"
        | "Atlantic Standard Time"
        | "British Columbia Standard Time"
        | "Canada Central Standard Time"
        | "Central America Standard Time"
        | "Central Standard Time"
        | "Central Standard Time (Mexico)"
        | "Cuba Standard Time"
        | "Eastern Standard Time"
        | "Eastern Standard Time (Mexico)"
        | "Greenland Standard Time"
        | "Haiti Standard Time"
        | "Manitoba Standard Time"
        | "Mountain Standard Time"
        | "Mountain Standard Time (Mexico)"
        | "Newfoundland Standard Time"
        | "Pacific Standard Time"
        | "Pacific Standard Time (Mexico)"
        | "Saint Pierre Standard Time"
        | "Turks And Caicos Standard Time"
        | "US Eastern Standard Time"
        | "US Mountain Standard Time"
        | "Yukon Standard Time" => TzRegion::NorthAmerica,

        "Argentina Standard Time"
        | "Bahia Standard Time"
        | "Central Brazilian Standard Time"
        | "E. South America Standard Time"
        | "Easter Island Standard Time"
        | "Magallanes Standard Time"
        | "Montevideo Standard Time"
        | "Pacific SA Standard Time"
        | "Paraguay Standard Time"
        | "SA Eastern Standard Time"
        | "SA Pacific Standard Time"
        | "SA Western Standard Time"
        | "Tocantins Standard Time"
        | "Venezuela Standard Time" => TzRegion::SouthAmerica,

        "UTC"
        | "UTC+12"
        | "UTC+13"
        | "UTC-02"
        | "UTC-08"
        | "UTC-09"
        | "UTC-11"
        | "Mid-Atlantic Standard Time" => TzRegion::Neutral,

        _ => TzRegion::Unknown,
    }
}

fn order_candidates(
    installed: &[InstalledTz],
    preferred_win_tz: &str,
    utc_offset_hint: Option<&str>,
) -> Vec<InstalledTz> {
    let mut ordered: Vec<InstalledTz> = Vec::new();
    let push_unique = |list: &mut Vec<InstalledTz>, tz: &InstalledTz| {
        if !list
            .iter()
            .any(|x| x.key_name.eq_ignore_ascii_case(&tz.key_name))
        {
            list.push(tz.clone());
        }
    };

    // 1. Exact match (preferring entries confirmed by live `tzutil /l`)
    if !preferred_win_tz.is_empty() {
        if let Some(exact) = installed
            .iter()
            .find(|t| t.from_tzutil_list && t.key_name.eq_ignore_ascii_case(preferred_win_tz))
            .or_else(|| {
                installed
                    .iter()
                    .find(|t| t.key_name.eq_ignore_ascii_case(preferred_win_tz))
            })
        {
            push_unique(&mut ordered, exact);
        }
    }

    // 2. Strictly same-region siblings that exist on this PC
    let (siblings, known_offset) = if preferred_win_tz.is_empty() {
        (&[][..], None)
    } else {
        let (sibs, off) = regional_siblings_and_offset(preferred_win_tz);
        (
            sibs,
            off.or_else(|| crate::presets::windows_tz_std_offset(preferred_win_tz)),
        )
    };
    for sib in siblings {
        if let Some(found) = installed
            .iter()
            .find(|t| t.from_tzutil_list && t.key_name.eq_ignore_ascii_case(sib))
            .or_else(|| {
                installed
                    .iter()
                    .find(|t| t.key_name.eq_ignore_ascii_case(sib))
            })
        {
            push_unique(&mut ordered, found);
        }
    }

    // 3. Region-isolated offset match ONLY when exact + sibling didn't find anything
    //    (e.g., stripped Windows edition or unmapped GeoIP string).
    //    NEVER cross-assigns Morocco Standard Time (Ramadan reverse-DST) or wrong-continent zones!
    let wants_morocco = preferred_win_tz.eq_ignore_ascii_case("Morocco Standard Time");
    let target_region = tz_region(preferred_win_tz);
    if ordered.is_empty() {
        let target_offset =
            known_offset.or_else(|| utc_offset_hint.and_then(parse_utc_offset_minutes));
        if let Some(off_min) = target_offset {
            let allow_base = |t: &InstalledTz| {
                wants_morocco || !t.key_name.eq_ignore_ascii_case("Morocco Standard Time")
            };

            // 3a. Same geographic region + exact standard offset
            if !matches!(target_region, TzRegion::Unknown | TzRegion::Neutral) {
                for tz in installed.iter().filter(|t| {
                    allow_base(t)
                        && tz_region(&t.key_name) == target_region
                        && t.std_offset_minutes == off_min
                        && t.from_tzutil_list
                }) {
                    push_unique(&mut ordered, tz);
                }
                for tz in installed.iter().filter(|t| {
                    allow_base(t)
                        && tz_region(&t.key_name) == target_region
                        && t.std_offset_minutes == off_min
                }) {
                    push_unique(&mut ordered, tz);
                }
            }

            // 3b. Neutral UTC±XX zone with exact standard offset
            if ordered.is_empty() {
                for tz in installed.iter().filter(|t| {
                    tz_region(&t.key_name) == TzRegion::Neutral && t.std_offset_minutes == off_min
                }) {
                    push_unique(&mut ordered, tz);
                }
            }

            // 3c. Generic fallback ONLY when preferred_win_tz was unknown/empty (not a known region)
            //     — for known regions with no same-region/neutral zone installed, leaving `ordered`
            //     empty lets `set_system_timezone_reliable` use `SetDynamicTimeZoneInformation`
            //     directly with the exact target `TimeZoneKeyName` and offset instead of picking a
            //     wrong continent!
            if ordered.is_empty() && matches!(target_region, TzRegion::Unknown | TzRegion::Neutral) {
                let allow_generic = |t: &InstalledTz| {
                    allow_base(t) && tz_region(&t.key_name) != TzRegion::Africa
                };
                for tz in installed.iter().filter(|t| {
                    allow_generic(t)
                        && t.from_tzutil_list
                        && t.std_offset_minutes == off_min
                        && t.observes_dst
                }) {
                    push_unique(&mut ordered, tz);
                }
                for tz in installed.iter().filter(|t| {
                    allow_generic(t) && t.from_tzutil_list && t.std_offset_minutes == off_min
                }) {
                    push_unique(&mut ordered, tz);
                }
                for tz in installed.iter().filter(|t| {
                    allow_generic(t) && t.std_offset_minutes == off_min && t.observes_dst
                }) {
                    push_unique(&mut ordered, tz);
                }
                for tz in installed
                    .iter()
                    .filter(|t| allow_generic(t) && t.std_offset_minutes == off_min)
                {
                    push_unique(&mut ordered, tz);
                }
                // Only apply -60m summer-DST heuristic when offset came solely from an unmapped GeoIP string
                if known_offset.is_none() {
                    for tz in installed.iter().filter(|t| {
                        allow_generic(t)
                            && t.std_offset_minutes == off_min - 60
                            && t.observes_dst
                    }) {
                        push_unique(&mut ordered, tz);
                    }
                }
            }
        }
    }

    ordered
}

/// Resolves the best valid Windows timezone ID installed on THIS PC synchronously.
pub fn resolve_best_installed_timezone(
    preferred_win_tz: &str,
    utc_offset_hint: Option<&str>,
) -> String {
    let installed = enumerate_installed_sync();
    let candidates = order_candidates(&installed, preferred_win_tz, utc_offset_hint);
    if let Some(first) = candidates.first() {
        return first.key_name.clone();
    }
    if preferred_win_tz.is_empty() {
        "UTC".to_string()
    } else {
        preferred_win_tz.to_string()
    }
}

/// Checks whether two Windows timezone IDs are identical, equivalent regional siblings,
/// or have the same active UTC offset on this PC.
pub fn are_equivalent_timezones(current_sys_tz: &str, target_tz: &str) -> bool {
    if current_sys_tz.eq_ignore_ascii_case(target_tz) {
        return true;
    }
    #[cfg(not(windows))]
    {
        if let (Some(w1), Some(w2)) = (
            crate::presets::iana_to_windows_timezone(current_sys_tz),
            crate::presets::iana_to_windows_timezone(target_tz),
        ) {
            if w1.eq_ignore_ascii_case(w2) {
                return true;
            }
        }
    }
    let (sibs_a, off_a) = regional_siblings_and_offset(current_sys_tz);
    if sibs_a.iter().any(|s| s.eq_ignore_ascii_case(target_tz)) {
        return true;
    }
    let (sibs_b, off_b) = regional_siblings_and_offset(target_tz);
    if sibs_b.iter().any(|s| s.eq_ignore_ascii_case(current_sys_tz)) {
        return true;
    }
    // Check live Windows UTC offset against target offset (covers ALL 144 Windows TZ IDs + fallback!)
    let expected_off = off_b
        .or_else(|| crate::presets::windows_tz_std_offset(target_tz))
        .or(off_a)
        .or_else(|| crate::presets::windows_tz_std_offset(current_sys_tz));
    if let (Some(live_off), Some(exp)) = (get_current_utc_offset_minutes(), expected_off) {
        if live_off == exp {
            return true;
        }
    }
    false
}

/// Sets system timezone reliably across EVERY Windows 10/11 PC (tzutil/PowerShell/Win32)
/// and Linux (timedatectl / /etc/localtime atomic symlink).
#[cfg(windows)]
pub async fn set_system_timezone_reliable(
    preferred_win_tz: &str,
    utc_offset_hint: Option<&str>,
) -> Result<String, String> {
    let installed = enumerate_all_installed_timezones().await;
    let candidates = order_candidates(&installed, preferred_win_tz, utc_offset_hint);
    let tzutil = tzutil_exe_path();
    let mut last_err = String::new();

    // Try every verified installed candidate on this PC
    for cand in &candidates {
        // Method 1 (Primary): tzutil.exe /s <verified_key>
        let res = run_exe(&tzutil, &["/s", &cand.key_name], 3500).await;
        if res.ok {
            broadcast_tz_change();
            return Ok(cand.key_name.clone());
        }
        last_err = if !res.stderr.is_empty() {
            res.stderr
        } else if !res.stdout.is_empty() {
            res.stdout
        } else {
            format!("tzutil rejected \"{}\"", cand.key_name)
        };

        // Method 2: PowerShell Set-TimeZone -Id '<verified_key>'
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
        if ps_res.ok {
            broadcast_tz_change();
            return Ok(cand.key_name.clone());
        }

        // Method 3: Native Win32 SetDynamicTimeZoneInformation
        #[cfg(windows)]
        if let Some(ref raw_dtzi) = cand.raw {
            if set_timezone_native_dynamic(raw_dtzi) {
                return Ok(cand.key_name.clone());
            }
        }
    }

    // Method 4 (Nuclear Guaranteed Fallback — zero registry dependency!):
    // Directly sets the Windows kernel UTC offset + preserves TimeZoneKeyName across ALL 144 Windows TZ IDs!
    let (_, known_offset) = regional_siblings_and_offset(preferred_win_tz);
    let target_offset = known_offset
        .or_else(|| crate::presets::windows_tz_std_offset(preferred_win_tz))
        .or_else(|| utc_offset_hint.and_then(parse_utc_offset_minutes));
    #[cfg(windows)]
    if let Some(off_min) = target_offset {
        let label = if !preferred_win_tz.is_empty() {
            preferred_win_tz.to_string()
        } else {
            let sign = if off_min >= 0 { '+' } else { '-' };
            let abs = off_min.abs();
            format!("UTC{}{:02}:{:02}", sign, abs / 60, abs % 60)
        };
        if set_timezone_native_offset_fallback(&label, off_min) {
            return Ok(label);
        }
    }

    Err(format!(
        "Failed to set timezone \"{}\" (installed={} candidates={}): {}",
        preferred_win_tz,
        installed.len(),
        candidates.len(),
        if last_err.is_empty() {
            "No compatible timezone found on this PC".to_string()
        } else {
            last_err
        }
    ))
}

#[cfg(not(windows))]
fn is_safe_iana_tz(tz: &str) -> bool {
    !tz.is_empty()
        && !tz.contains("..")
        && !tz.starts_with('/')
        && tz
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "/_+-".contains(c))
}

#[cfg(target_os = "linux")]
fn set_unix_localtime_symlink(iana_tz: &str) -> Result<(), String> {
    let zone_file = std::path::PathBuf::from("/usr/share/zoneinfo").join(iana_tz);
    if !zone_file.exists() {
        return Err(format!("Timezone file {:?} not found.", zone_file));
    }
    let tmp_link = std::path::Path::new("/etc/.localtime.geoshield.tmp");
    let _ = std::fs::remove_file(tmp_link);
    std::os::unix::fs::symlink(&zone_file, tmp_link).map_err(|e| e.to_string())?;
    std::fs::rename(tmp_link, "/etc/localtime").map_err(|e| e.to_string())?;
    let _ = std::fs::write("/etc/timezone", format!("{}\n", iana_tz));
    Ok(())
}

#[cfg(target_os = "macos")]
fn set_unix_localtime_symlink(iana_tz: &str) -> Result<(), String> {
    let zone_file = [
        std::path::PathBuf::from("/var/db/timezone/zoneinfo").join(iana_tz),
        std::path::PathBuf::from("/usr/share/zoneinfo").join(iana_tz),
    ]
    .into_iter()
    .find(|p| p.exists())
    .ok_or_else(|| format!("macOS timezone file for \"{}\" not found.", iana_tz))?;
    let tmp_link = std::path::Path::new("/etc/.localtime.geoshield.tmp");
    let _ = std::fs::remove_file(tmp_link);
    std::os::unix::fs::symlink(&zone_file, tmp_link).map_err(|e| e.to_string())?;
    std::fs::rename(tmp_link, "/etc/localtime").map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(target_os = "linux")]
pub async fn set_system_timezone_reliable(
    preferred_iana_tz: &str,
    _utc_offset_hint: Option<&str>,
) -> Result<String, String> {
    let iana = preferred_iana_tz.trim();
    if !is_safe_iana_tz(iana) {
        return Err(format!("Invalid IANA timezone \"{}\".", iana));
    }

    let res = run_exe("timedatectl", &["set-timezone", iana], 4000).await;
    if res.ok {
        return Ok(iana.to_string());
    }

    if set_unix_localtime_symlink(iana).is_ok() {
        return Ok(iana.to_string());
    }

    let detail = if !res.stderr.is_empty() {
        res.stderr
    } else {
        "Root privileges (pkexec/sudo) required to change Linux system timezone.".to_string()
    };
    Err(format!("Failed to set Linux timezone \"{}\": {}", iana, detail))
}

#[cfg(target_os = "macos")]
pub async fn set_system_timezone_reliable(
    preferred_iana_tz: &str,
    _utc_offset_hint: Option<&str>,
) -> Result<String, String> {
    let iana = preferred_iana_tz.trim();
    if !is_safe_iana_tz(iana) {
        return Err(format!("Invalid IANA timezone \"{}\".", iana));
    }

    let res = run_exe("systemsetup", &["-settimezone", iana], 4000).await;
    if res.ok {
        return Ok(iana.to_string());
    }

    if set_unix_localtime_symlink(iana).is_ok() {
        return Ok(iana.to_string());
    }

    let detail = if !res.stderr.is_empty() {
        res.stderr
    } else {
        "Administrator privileges required to change macOS system timezone.".to_string()
    };
    Err(format!("Failed to set macOS timezone \"{}\": {}", iana, detail))
}

/// Synchronous timezone restore for shutdown/exit.
#[cfg(windows)]
pub fn restore_system_timezone_sync(original_tz: &str) {
    let tzutil = tzutil_exe_path();
    if crate::win_utils::run_exe_sync(&tzutil, &["/s", original_tz]) {
        broadcast_tz_change();
        return;
    }
    let installed = enumerate_installed_sync();
    if let Some(found) = installed
        .iter()
        .find(|t| t.key_name.eq_ignore_ascii_case(original_tz))
    {
        if let Some(ref raw) = found.raw {
            if set_timezone_native_dynamic(raw) {
                return;
            }
        }
        let _ = set_timezone_native_offset_fallback(&found.key_name, found.std_offset_minutes);
        return;
    }
    let (_, known_off) = regional_siblings_and_offset(original_tz);
    if let Some(off_min) = known_off.or_else(|| crate::presets::windows_tz_std_offset(original_tz))
    {
        let _ = set_timezone_native_offset_fallback(original_tz, off_min);
    }
}

#[cfg(target_os = "linux")]
pub fn restore_system_timezone_sync(original_tz: &str) {
    let iana = original_tz.trim();
    if !is_safe_iana_tz(iana) {
        return;
    }
    if crate::win_utils::run_exe_sync("timedatectl", &["set-timezone", iana]) {
        return;
    }
    let _ = set_unix_localtime_symlink(iana);
}

#[cfg(target_os = "macos")]
pub fn restore_system_timezone_sync(original_tz: &str) {
    let iana = original_tz.trim();
    if !is_safe_iana_tz(iana) {
        return;
    }
    if crate::win_utils::run_exe_sync("systemsetup", &["-settimezone", iana]) {
        return;
    }
    let _ = set_unix_localtime_symlink(iana);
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
        assert_eq!(
            parse_utc_offset_minutes("(UTC+01:00) Amsterdam, Berlin, Bern, Rome"),
            Some(60)
        );
        assert_eq!(
            parse_utc_offset_minutes("(UTC) Coordinated Universal Time"),
            Some(0)
        );
    }

    #[test]
    fn parses_tzutil_list() {
        let sample = "(UTC+01:00) Amsterdam, Berlin, Bern, Rome, Stockholm, Vienna\r\nW. Europe Standard Time\r\n\r\n(UTC+01:00) Brussels, Copenhagen, Madrid, Paris\r\nRomance Standard Time\r\n";
        let parsed = parse_tzutil_list_output(sample);
        assert_eq!(parsed.len(), 2);
        assert_eq!(parsed[0].key_name, "W. Europe Standard Time");
        assert_eq!(parsed[0].std_offset_minutes, 60);
        assert_eq!(parsed[1].key_name, "Romance Standard Time");
        assert_eq!(parsed[1].std_offset_minutes, 60);
    }

    #[test]
    fn resolves_installed_windows_timezones() {
        let cur = get_current_windows_timezone_fast();
        assert!(cur.is_some());
        let installed = enumerate_installed_sync();
        let eu_cands = order_candidates(&installed, "W. Europe Standard Time", Some("+01:00"));
        assert!(!eu_cands.is_empty());
        assert_eq!(eu_cands[0].key_name, "W. Europe Standard Time");
        assert!(
            !eu_cands
                .iter()
                .any(|c| c.key_name.eq_ignore_ascii_case("Morocco Standard Time")
                    || c.key_name.eq_ignore_ascii_case("W. Central Africa Standard Time")),
            "European UTC+1 must NEVER include Morocco or West Central Africa!"
        );
        let fallback_unknown = resolve_best_installed_timezone("NonExistent Fake TZ", Some("+01:00"));
        assert_ne!(fallback_unknown, "NonExistent Fake TZ");
        assert_ne!(fallback_unknown, "Morocco Standard Time");
        let empty_with_offset = resolve_best_installed_timezone("", Some("-05:00"));
        assert!(!empty_with_offset.is_empty());
        assert_ne!(empty_with_offset, "UTC");
    }

    #[test]
    fn exhaustive_all_cldr_zones_and_countries_never_cross_contaminate() {
        use crate::geo_data::{
            ALL_COUNTRY_METADATA, CLDR_IANA_TO_WINDOWS_TZ, WINDOWS_TZ_STD_OFFSETS,
        };
        use crate::presets::{get_country_metadata, location_presets, windows_tz_std_offset};

        let installed = enumerate_installed_sync();
        assert!(
            installed.len() >= 100,
            "Expected >= 100 installed Windows timezones, got {}",
            installed.len()
        );

        // 0. Verify ALL 3 tables are strictly sorted in ASCII byte order for binary_search
        //    and ALL 144 Windows Timezone IDs have an explicit geographic region!
        assert!(CLDR_IANA_TO_WINDOWS_TZ.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(WINDOWS_TZ_STD_OFFSETS.windows(2).all(|w| w[0].0 < w[1].0));
        assert!(ALL_COUNTRY_METADATA.windows(2).all(|w| w[0].0 < w[1].0));

        for &(win_tz, _) in WINDOWS_TZ_STD_OFFSETS {
            assert_ne!(
                tz_region(win_tz),
                TzRegion::Unknown,
                "Windows TZ '{}' is missing from tz_region() classification!",
                win_tz
            );
        }

        // 1. Verify EVERY SINGLE ONE of the 600 CLDR + IANA tzdb timezones!
        for &(iana, win_tz) in CLDR_IANA_TO_WINDOWS_TZ {
            assert_eq!(
                crate::presets::iana_to_windows_timezone(iana),
                Some(win_tz),
                "Binary search lookup failed for IANA '{}'",
                iana
            );
            let expected_std = windows_tz_std_offset(win_tz).unwrap_or_else(|| {
                panic!(
                    "Missing standard offset for CLDR Windows TZ '{}' (from IANA '{}')",
                    win_tz, iana
                )
            });
            let expected_region = tz_region(win_tz);
            assert_ne!(
                expected_region,
                TzRegion::Unknown,
                "Unclassified CLDR Windows TZ '{}' for IANA '{}'",
                win_tz,
                iana
            );

            let cands = order_candidates(&installed, win_tz, None);
            assert!(
                !cands.is_empty(),
                "No installed candidate found for IANA '{}' -> '{}'",
                iana,
                win_tz
            );
            // Primary candidate must ALWAYS match the target standard UTC offset!
            assert_eq!(
                cands[0].std_offset_minutes, expected_std,
                "Primary candidate '{}' (offset {}) mismatched expected offset {} for IANA '{}' -> '{}'",
                cands[0].key_name, cands[0].std_offset_minutes, expected_std, iana, win_tz
            );

            // Every returned candidate must stay within the same region (or Neutral UTC±XX)
            for c in &cands {
                let cr = tz_region(&c.key_name);
                if expected_region != TzRegion::Neutral {
                    assert!(
                        cr == expected_region || cr == TzRegion::Neutral,
                        "Cross-region contamination! IANA '{}' ('{}', {:?}) included candidate '{}' ({:?})",
                        iana,
                        win_tz,
                        expected_region,
                        c.key_name,
                        cr
                    );
                }
            }

            // No European, American, Asian, or Oceanian IANA zone may EVER map to Morocco!
            if iana.starts_with("Europe/")
                || iana.starts_with("America/")
                || iana.starts_with("Asia/")
                || iana.starts_with("Australia/")
                || iana.starts_with("Pacific/")
            {
                assert!(
                    !cands
                        .iter()
                        .any(|c| c.key_name.eq_ignore_ascii_case("Morocco Standard Time")),
                    "IANA '{}' ('{}') leaked Morocco Standard Time!",
                    iana,
                    win_tz
                );
            }

            // Simulate a stripped Windows build where `win_tz` itself is missing from Registry:
            // verify fallback NEVER cross-contaminates continents and NEVER mismatches offset!
            let stripped: Vec<InstalledTz> = installed
                .iter()
                .filter(|z| !z.key_name.eq_ignore_ascii_case(win_tz))
                .cloned()
                .collect();
            let stripped_cands = order_candidates(&stripped, win_tz, None);
            for c in &stripped_cands {
                assert_eq!(
                    c.std_offset_minutes, expected_std,
                    "Stripped-Windows fallback '{}' (offset {}) mismatched expected offset {} for IANA '{}' -> '{}'",
                    c.key_name, c.std_offset_minutes, expected_std, iana, win_tz
                );
                let cr = tz_region(&c.key_name);
                if expected_region != TzRegion::Neutral {
                    assert!(
                        cr == expected_region || cr == TzRegion::Neutral,
                        "Stripped-Windows cross-region contamination! IANA '{}' ('{}', {:?}) fell back to '{}' ({:?})",
                        iana,
                        win_tz,
                        expected_region,
                        c.key_name,
                        cr
                    );
                }
            }

            // North American US/CA zones must NEVER include South American timezones!
            if iana.starts_with("America/New_York")
                || iana.starts_with("America/Toronto")
                || iana.starts_with("America/Chicago")
                || iana.starts_with("America/Los_Angeles")
            {
                for c in &cands {
                    assert!(
                        !c.key_name.contains("SA ") && !c.key_name.contains("South America"),
                        "North America zone '{}' leaked South American candidate '{}'",
                        iana,
                        c.key_name
                    );
                }
            }
        }

        // 2. Verify ALL 249 countries have valid positive GeoIDs & non-empty BCP-47 locales!
        assert!(ALL_COUNTRY_METADATA.len() >= 240);
        for &(iso, gid, loc) in ALL_COUNTRY_METADATA {
            assert_eq!(iso.len(), 2);
            assert!(gid > 0, "Invalid GeoID for {}", iso);
            assert!(loc.contains('-'), "Invalid locale '{}' for {}", loc, iso);
            let meta = get_country_metadata(iso);
            assert_eq!(meta.windows_geo_id, gid);
        }

        // 3. Verify all built-in Location Presets match CLDR & Country tables!
        for p in location_presets() {
            let mapped = crate::presets::iana_to_windows_timezone(&p.iana_timezone);
            assert!(mapped.is_some(), "Preset {} IANA {} unmapped", p.id, p.iana_timezone);
            let meta = get_country_metadata(&p.country_code);
            assert_eq!(meta.windows_geo_id, p.windows_geo_id, "Preset {} GeoID mismatch", p.id);
        }
    }
}
