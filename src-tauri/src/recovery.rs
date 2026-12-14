use crate::models::SystemStateSnapshot;
#[cfg(windows)]
use crate::win_utils::{
    delete_registry_value, escape_ps_single_quoted, run_exe_sync, set_registry_sz,
};
use std::path::PathBuf;

#[cfg(windows)]
const RUNONCE_HKLM: &str = "HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\RunOnce";
#[cfg(windows)]
const RUNONCE_HKCU: &str = "HKCU\\Software\\Microsoft\\Windows\\CurrentVersion\\RunOnce";
#[cfg(windows)]
const RUNONCE_VALUE_NAME: &str = "GeoShieldSafetyRestore";

pub struct RecoveryScriptService {
    base_dir: PathBuf,
    script_path: PathBuf,
    snapshot_path: PathBuf,
}

impl RecoveryScriptService {
    pub fn new(base_dir: PathBuf) -> Self {
        #[cfg(windows)]
        let script_path = base_dir.join("restore-defaults.ps1");
        #[cfg(not(windows))]
        let script_path = base_dir.join("restore-defaults.sh");
        let snapshot_path = base_dir.join("original_snapshot.json");
        Self {
            base_dir,
            script_path,
            snapshot_path,
        }
    }

    #[cfg(windows)]
    pub fn write_and_arm(&self, snapshot: &SystemStateSnapshot, is_admin: bool) {
        let _ = std::fs::create_dir_all(&self.base_dir);
        let mut lines: Vec<String> = vec![
            "$ErrorActionPreference = 'SilentlyContinue'".to_string(),
            "Get-NetFirewallRule -DisplayName 'GeoShield_*' | Remove-NetFirewallRule".to_string(),
            "Set-NetFirewallProfile -Profile Domain,Private,Public -DefaultOutboundAction Allow".to_string(),
        ];

        if let Some(ref tz) = snapshot.original_windows_timezone {
            if !tz.is_empty() && tz.chars().all(|c| c.is_ascii_alphanumeric() || " .-+()/".contains(c)) {
                lines.push(format!("& tzutil.exe /s '{}'", escape_ps_single_quoted(tz)));
            }
        }

        if let Some(geo_id) = snapshot.original_geo_id {
            lines.push(format!(
                "& reg.exe add 'HKCU\\Control Panel\\International\\Geo' /v 'Nation' /t REG_SZ /d '{}' /f | Out-Null",
                geo_id
            ));
        }

        if let Some(ref loc) = snapshot.original_locale {
            if !loc.is_empty() && loc.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                lines.push(format!(
                    "& reg.exe add 'HKCU\\Control Panel\\International' /v 'LocaleName' /t REG_SZ /d '{}' /f | Out-Null",
                    escape_ps_single_quoted(loc)
                ));
            }
        }

        for entry in &snapshot.registry_backups {
            let k = escape_ps_single_quoted(&entry.key_path);
            let v = escape_ps_single_quoted(&entry.value_name);
            if !entry.existed {
                lines.push(format!("& reg.exe delete '{}' /v '{}' /f | Out-Null", k, v));
            } else {
                let t = if entry.value_type.as_deref() == Some("REG_DWORD") {
                    "REG_DWORD"
                } else {
                    "REG_SZ"
                };
                let d = escape_ps_single_quoted(entry.value_data.as_deref().unwrap_or(""));
                lines.push(format!(
                    "& reg.exe add '{}' /v '{}' /t {} /d '{}' /f | Out-Null",
                    k, v, t, d
                ));
            }
        }

        lines.push("& ipconfig.exe /flushdns | Out-Null".to_string());
        lines.push(format!(
            "Remove-Item -Path '{}' -Force",
            escape_ps_single_quoted(&self.snapshot_path.to_string_lossy())
        ));
        lines.push(format!(
            "Remove-Item -Path '{}' -Force",
            escape_ps_single_quoted(&self.script_path.to_string_lossy())
        ));

        let _ = std::fs::write(&self.script_path, lines.join("\r\n"));

        let cmd = format!(
            "powershell.exe -NoProfile -WindowStyle Hidden -ExecutionPolicy Bypass -File \"{}\"",
            self.script_path.to_string_lossy()
        );
        set_registry_sz(RUNONCE_HKCU, RUNONCE_VALUE_NAME, &cmd);
        if is_admin {
            set_registry_sz(RUNONCE_HKLM, RUNONCE_VALUE_NAME, &cmd);
        }
    }

    #[cfg(target_os = "linux")]
    pub fn write_and_arm(&self, snapshot: &SystemStateSnapshot, _is_admin: bool) {
        let _ = std::fs::create_dir_all(&self.base_dir);
        let mut lines = vec![
            "#!/bin/sh".to_string(),
            "nft delete table inet geoshield 2>/dev/null || true".to_string(),
            "rm -f /etc/opt/chrome/policies/managed/geoshield-webrtc.json /etc/chromium/policies/managed/geoshield-webrtc.json /etc/opt/edge/policies/managed/geoshield-webrtc.json /etc/brave/policies/managed/geoshield-webrtc.json /etc/vivaldi/policies/managed/geoshield-webrtc.json /etc/opt/chrome/policies/managed/geoshield-dns.json /etc/chromium/policies/managed/geoshield-dns.json /etc/opt/edge/policies/managed/geoshield-dns.json /etc/brave/policies/managed/geoshield-dns.json /etc/vivaldi/policies/managed/geoshield-dns.json 2>/dev/null || true".to_string(),
        ];
        if let Some(ref tz) = snapshot.original_windows_timezone {
            if !tz.is_empty()
                && !tz.contains("..")
                && tz.chars().all(|c| c.is_ascii_alphanumeric() || "/_+-".contains(c))
            {
                lines.push(format!("timedatectl set-timezone '{}' 2>/dev/null || true", tz));
            }
        }
        lines.push(format!(
            "rm -f '{}' '{}'",
            self.snapshot_path.to_string_lossy(),
            self.script_path.to_string_lossy()
        ));
        let _ = std::fs::write(&self.script_path, lines.join("\n"));
    }

    #[cfg(target_os = "macos")]
    pub fn write_and_arm(&self, snapshot: &SystemStateSnapshot, _is_admin: bool) {
        let _ = std::fs::create_dir_all(&self.base_dir);
        let mut lines = vec![
            "#!/bin/sh".to_string(),
            "pfctl -a com.geoshield -F all 2>/dev/null || true".to_string(),
            "pfctl -f /etc/pf.conf 2>/dev/null || true".to_string(),
            "rm -f /tmp/geoshield-pf-*.conf 2>/dev/null || true".to_string(),
        ];
        if let Some(ref tz) = snapshot.original_windows_timezone {
            if !tz.is_empty()
                && !tz.contains("..")
                && tz.chars().all(|c| c.is_ascii_alphanumeric() || "/_+-".contains(c))
            {
                lines.push(format!("systemsetup -settimezone '{}' 2>/dev/null || true", tz));
            }
        }
        lines.push(format!(
            "rm -f '{}' '{}'",
            self.snapshot_path.to_string_lossy(),
            self.script_path.to_string_lossy()
        ));
        let _ = std::fs::write(&self.script_path, lines.join("\n"));
    }

    #[cfg(windows)]
    pub fn disarm(&self, is_admin: bool) {
        delete_registry_value(RUNONCE_HKCU, RUNONCE_VALUE_NAME);
        if is_admin {
            delete_registry_value(RUNONCE_HKLM, RUNONCE_VALUE_NAME);
        }
        let _ = std::fs::remove_file(&self.script_path);
    }

    #[cfg(not(windows))]
    pub fn disarm(&self, _is_admin: bool) {
        let _ = std::fs::remove_file(&self.script_path);
    }

    /// Synchronous ultra-fast restore on Windows shutdown/logoff/quit.
    #[cfg(windows)]
    pub fn restore_sync_now(&self, snapshot: Option<&SystemStateSnapshot>, is_admin: bool) {
        if let Some(snap) = snapshot {
            // 1. Native registry restores (< 1 ms!)
            for entry in &snap.registry_backups {
                crate::win_utils::restore_registry_entry(entry);
            }
            if let Some(geo_id) = snap.original_geo_id {
                set_registry_sz(
                    "HKCU\\Control Panel\\International\\Geo",
                    "Nation",
                    &geo_id.to_string(),
                );
            }
            if let Some(ref loc) = snap.original_locale {
                set_registry_sz("HKCU\\Control Panel\\International", "LocaleName", loc);
            }
            crate::win_utils::broadcast_intl_change();
            // 2. Timezone restore (native Win32 first, < 1 ms)
            if is_admin {
                if let Some(ref tz) = snap.original_windows_timezone {
                    crate::timezone::restore_system_timezone_sync(tz);
                }
                // 3. Remove created firewall rules
                for rule in &snap.created_firewall_rules {
                    let arg = format!("name={}", rule);
                    run_exe_sync("netsh.exe", &["advfirewall", "firewall", "delete", "rule", &arg]);
                }
                run_exe_sync("ipconfig.exe", &["/flushdns"]);
            }
            let _ = std::fs::remove_file(&self.snapshot_path);
            self.disarm(is_admin);
            return;
        }

        // Fallback: if a recovery script is sitting on disk without in-memory snapshot, run it synchronously
        if self.script_path.exists() {
            let p = self.script_path.to_string_lossy().to_string();
            run_exe_sync(
                "powershell.exe",
                &[
                    "-NoProfile",
                    "-WindowStyle",
                    "Hidden",
                    "-ExecutionPolicy",
                    "Bypass",
                    "-File",
                    &p,
                ],
            );
            self.disarm(is_admin);
        }
    }

    /// Synchronous ultra-fast restore on Linux SIGTERM/SIGINT/quit.
    #[cfg(target_os = "linux")]
    pub fn restore_sync_now(&self, snapshot: Option<&SystemStateSnapshot>, is_admin: bool) {
        if is_admin {
            crate::protections::delete_nft_table_sync();
            crate::protections::remove_browser_policy_files_sync();
            if let Some(snap) = snapshot {
                if let Some(ref tz) = snap.original_windows_timezone {
                    crate::timezone::restore_system_timezone_sync(tz);
                }
            }
        }
        let _ = std::fs::remove_file(&self.snapshot_path);
        self.disarm(is_admin);
    }

    /// Synchronous ultra-fast restore on macOS SIGTERM/SIGINT/quit.
    #[cfg(target_os = "macos")]
    pub fn restore_sync_now(&self, snapshot: Option<&SystemStateSnapshot>, is_admin: bool) {
        if is_admin {
            crate::protections::flush_pf_anchor_sync();
            crate::protections::remove_browser_policy_files_sync();
            if let Some(snap) = snapshot {
                if let Some(ref tz) = snap.original_windows_timezone {
                    crate::timezone::restore_system_timezone_sync(tz);
                }
            }
        }
        let _ = std::fs::remove_file(&self.snapshot_path);
        self.disarm(is_admin);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_script_rejects_injection_and_disarms_cleanly() {
        let tmp = std::env::temp_dir().join(format!(
            "geoshield-recovery-test-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let svc = RecoveryScriptService::new(tmp.clone());

        let snap = SystemStateSnapshot {
            original_windows_timezone: Some("Europe/Berlin'; rm -rf /; '".into()),
            original_locale: Some("en-US; whoami".into()),
            ..Default::default()
        };

        svc.write_and_arm(&snap, false);
        let script = std::fs::read_to_string(&svc.script_path).expect("recovery script written");
        assert!(
            !script.contains("rm -rf") && !script.contains("whoami"),
            "Recovery script must reject shell/PowerShell injection in timezone/locale!"
        );

        svc.disarm(false);
        assert!(!svc.script_path.exists(), "disarm() must remove recovery script");
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
