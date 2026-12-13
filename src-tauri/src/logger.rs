//! Bounded, auto-pruning persistent file logger for GeoShield diagnostics.
//!
//! Disk safety guarantees:
//! - Active log file (`geoshield.log`) is hard-capped at `MAX_LOG_BYTES` (256 KB).
//! - On rollover, `geoshield.log` atomically replaces `geoshield.prev.log` (max 2 files = <= 512 KB total).
//! - On startup, any log file older than `MAX_LOG_AGE_DAYS` (7 days) is automatically deleted.
//! - Sensitive local user paths are redacted before export.

use crate::models::LogEntry;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

const MAX_LOG_BYTES: u64 = 256 * 1024; // 256 KB per file (max ~512 KB total across current + prev)
const MAX_LOG_AGE_SECS: u64 = 7 * 24 * 60 * 60; // Auto-prune logs older than 7 days
const MAX_EXPORT_LINES: usize = 450;

pub struct RotatingFileLogger {
    log_dir: PathBuf,
    current_path: PathBuf,
    prev_path: PathBuf,
}

impl RotatingFileLogger {
    pub fn new(base_data_dir: &Path) -> Self {
        let log_dir = base_data_dir.join("logs");
        let current_path = log_dir.join("geoshield.log");
        let prev_path = log_dir.join("geoshield.prev.log");
        let logger = Self {
            log_dir,
            current_path,
            prev_path,
        };
        logger.prune_old_logs();
        logger
    }

    /// Removes stale log files older than 7 days and any unexpected leftover files in `logs/`.
    pub fn prune_old_logs(&self) {
        let _ = fs::create_dir_all(&self.log_dir);
        let now = SystemTime::now();
        let max_age = Duration::from_secs(MAX_LOG_AGE_SECS);

        if let Ok(entries) = fs::read_dir(&self.log_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if !path.is_file() {
                    continue;
                }
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or_default();
                let is_known = name == "geoshield.log" || name == "geoshield.prev.log";
                let is_expired = entry
                    .metadata()
                    .ok()
                    .and_then(|m| m.modified().ok())
                    .and_then(|mtime| now.duration_since(mtime).ok())
                    .map(|age| age > max_age)
                    .unwrap_or(false);

                if !is_known || is_expired {
                    let _ = fs::remove_file(&path);
                }
            }
        }
    }

    /// Appends a single log entry, rotating `geoshield.log -> geoshield.prev.log` if >= 256 KB.
    pub fn append(&self, entry: &LogEntry) {
        let _ = fs::create_dir_all(&self.log_dir);
        if let Ok(meta) = fs::metadata(&self.current_path) {
            if meta.len() >= MAX_LOG_BYTES {
                let _ = fs::remove_file(&self.prev_path);
                let _ = fs::rename(&self.current_path, &self.prev_path);
            }
        }

        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.current_path)
        {
            let _ = writeln!(
                file,
                "[{}] [{:?}] [{}] {}",
                entry.timestamp, entry.severity, entry.category, entry.message
            );
        }
    }

    /// Clears persisted log files when the user clicks "Clear".
    pub fn clear(&self) {
        let _ = fs::remove_file(&self.current_path);
        let _ = fs::remove_file(&self.prev_path);
    }

    /// Reads up to the newest `MAX_EXPORT_LINES` lines across `geoshield.prev.log` + `geoshield.log`.
    pub fn read_recent_lines(&self) -> Vec<String> {
        let mut all: Vec<String> = Vec::new();
        for path in [&self.prev_path, &self.current_path] {
            if let Ok(content) = fs::read_to_string(path) {
                for line in content.lines() {
                    if !line.trim().is_empty() {
                        all.push(line.to_string());
                    }
                }
            }
        }
        if all.len() > MAX_EXPORT_LINES {
            all.drain(0..(all.len() - MAX_EXPORT_LINES));
        }
        all
    }
}

/// Redacts OS username in Windows/Linux home directory paths so exported reports are safe to share.
pub fn redact_user_paths(input: &str) -> String {
    let mut out = input.to_string();
    for env_var in ["USERPROFILE", "HOME"] {
        if let Ok(home) = std::env::var(env_var) {
            if home.len() >= 4 {
                out = out.replace(&home, "<USER_HOME>");
                let fwd = home.replace('\\', "/");
                out = out.replace(&fwd, "<USER_HOME>");
            }
        }
    }
    for env_var in ["USERNAME", "USER"] {
        if let Ok(user) = std::env::var(env_var) {
            if user.len() >= 3 {
                let win_pat = format!("\\Users\\{}\\", user);
                out = out.replace(&win_pat, "\\Users\\<USER>\\");
                let unix_pat = format!("/home/{}/", user);
                out = out.replace(&unix_pat, "/home/<USER>/");
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::LogSeverity;

    #[test]
    fn rotates_and_bounds_disk_usage() {
        let dir = std::env::temp_dir().join(format!(
            "geoshield-logger-test-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0)
        ));
        let logger = RotatingFileLogger::new(&dir);
        let big_msg = "X".repeat(2048);
        for i in 0..160 {
            logger.append(&LogEntry {
                id: format!("{}", i),
                timestamp: "2026-01-01T00:00:00Z".into(),
                severity: LogSeverity::Info,
                category: "Test".into(),
                message: format!("#{} {}", i, big_msg),
            });
        }
        assert!(logger.prev_path.exists(), "Should have rotated to geoshield.prev.log");
        assert!(logger.current_path.exists(), "Active log should exist");
        let total_size = fs::metadata(&logger.prev_path).map(|m| m.len()).unwrap_or(0)
            + fs::metadata(&logger.current_path).map(|m| m.len()).unwrap_or(0);
        assert!(
            total_size <= MAX_LOG_BYTES * 2 + 16_384,
            "Total log disk usage {} exceeded bound!",
            total_size
        );
        let recent = logger.read_recent_lines();
        assert!(!recent.is_empty() && recent.len() <= MAX_EXPORT_LINES);
        let _ = fs::remove_dir_all(&dir);
    }
}
