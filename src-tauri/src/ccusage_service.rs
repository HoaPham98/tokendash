use crate::model::{AnalyticsReport, DashboardSummary, SessionsReport, UnifiedReport};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn ccusage_binary_name() -> &'static str {
    #[cfg(windows)]
    {
        "ccusage.exe"
    }
    #[cfg(not(windows))]
    {
        "ccusage"
    }
}

pub fn data_dir_fallback() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Ok(localappdata) = std::env::var("LOCALAPPDATA") {
            return PathBuf::from(localappdata);
        }
        if let Ok(userprofile) = std::env::var("USERPROFILE") {
            return PathBuf::from(userprofile).join("AppData").join("Local");
        }
        return PathBuf::from(r"C:\Users\Default\AppData\Local");
    }

    #[cfg(target_os = "macos")]
    {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join("Library").join("Application Support");
        }
        return PathBuf::from("/tmp");
    }

    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
            if !xdg.trim().is_empty() {
                return PathBuf::from(xdg);
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home).join(".local").join("share");
        }
        PathBuf::from("/tmp")
    }
}

pub fn get_appdata_bin_dir() -> PathBuf {
    data_dir_fallback().join("aiusage").join("bin")
}

pub fn get_appdata_ccusage_path() -> PathBuf {
    get_appdata_bin_dir().join(ccusage_binary_name())
}

pub fn query_binary_version(bin_path: &Path) -> Option<String> {
    let mut cmd = Command::new(bin_path);
    cmd.arg("-v");
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    if let Ok(out) = cmd.output() {
        if out.status.success() {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let version = if let Some(stripped) = s.strip_prefix("ccusage ") {
                stripped.trim().to_string()
            } else {
                s
            };
            return Some(version);
        }
    }
    None
}

pub fn find_existing_ccusage_binary() -> Option<PathBuf> {
    let bin_name = ccusage_binary_name();

    // 1. OS user data dir: aiusage/bin/ccusage[.exe]
    let appdata_bin = get_appdata_ccusage_path();
    if appdata_bin.is_file() {
        return Some(appdata_bin);
    }

    // 2. Next to current executable
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(parent) = exe_path.parent() {
            let candidate = parent.join("bin").join(bin_name);
            if candidate.is_file() {
                return Some(candidate);
            }
            let candidate2 = parent.join(bin_name);
            if candidate2.is_file() {
                return Some(candidate2);
            }
        }
    }

    // 3. System PATH
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(bin_name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}

struct CachedPayloads {
    summary: DashboardSummary,
    sessions: SessionsReport,
    analytics: AnalyticsReport,
    timestamp: Instant,
}

#[derive(Clone)]
pub struct UsageService {
    cached: Arc<Mutex<Option<CachedPayloads>>>,
}

impl UsageService {
    pub fn new() -> Self {
        Self {
            cached: Arc::new(Mutex::new(None)),
        }
    }

    pub fn find_ccusage_binary() -> Option<PathBuf> {
        if let Some(existing) = find_existing_ccusage_binary() {
            return Some(existing);
        }

        // On-demand bootstrap download from npm registry
        match crate::engine_updater::perform_engine_update() {
            Ok(ver) => {
                println!("Bootstrapped ccusage CLI v{} into {:?}", ver, get_appdata_ccusage_path());
                let appdata_bin = get_appdata_ccusage_path();
                if appdata_bin.is_file() {
                    return Some(appdata_bin);
                }
            }
            Err(e) => {
                eprintln!("On-demand ccusage bootstrap skipped/failed: {}", e);
            }
        }

        None
    }

    fn run_npx_fallback() -> Result<std::process::Output, String> {
        #[cfg(windows)]
        {
            let mut cmd = Command::new("cmd");
            cmd.args(["/C", "npx -y ccusage --sections daily,session,monthly -j -O"]);
            cmd.creation_flags(CREATE_NO_WINDOW);
            cmd.output()
                .map_err(|e| format!("Failed to execute npx fallback: {}", e))
        }
        #[cfg(not(windows))]
        {
            let mut cmd = Command::new("npx");
            cmd.args(["-y", "ccusage", "--sections", "daily,session,monthly", "-j", "-O"]);
            cmd.output()
                .map_err(|e| format!("Failed to execute npx fallback: {}", e))
        }
    }

    fn refresh_cache_internal(&self) -> Result<(DashboardSummary, SessionsReport, AnalyticsReport), String> {
        let output = if let Some(bin_path) = Self::find_ccusage_binary() {
            let mut cmd = Command::new(&bin_path);
            cmd.args(["--sections", "daily,session,monthly", "-j", "-O"]);
            #[cfg(windows)]
            cmd.creation_flags(CREATE_NO_WINDOW);
            let out = cmd.output().map_err(|e| format!("Failed to execute {:?}: {}", bin_path, e))?;
            if !out.status.success() {
                let mut fallback_cmd = Command::new(&bin_path);
                fallback_cmd.args(["-j", "-O"]);
                #[cfg(windows)]
                fallback_cmd.creation_flags(CREATE_NO_WINDOW);
                fallback_cmd.output().map_err(|e| format!("Fallback failed: {}", e))?
            } else {
                out
            }
        } else {
            Self::run_npx_fallback()?
        };

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("ccusage returned non-zero status: {}", stderr));
        }

        let unified: UnifiedReport = serde_json::from_slice(&output.stdout)
            .map_err(|e| format!("Failed to parse ccusage JSON output: {}", e))?;

        let summary = unified.to_summary();
        let sessions = unified.to_sessions_report();
        let mut analytics = unified.to_analytics_report();
        analytics.model_labels = crate::model_catalog::get_model_labels();

        if let Ok(mut guard) = self.cached.lock() {
            *guard = Some(CachedPayloads {
                summary: summary.clone(),
                sessions: sessions.clone(),
                analytics: analytics.clone(),
                timestamp: Instant::now(),
            });
        }

        Ok((summary, sessions, analytics))
    }

    pub fn fetch_data(&self, force_refresh: bool) -> Result<DashboardSummary, String> {
        if !force_refresh {
            if let Ok(guard) = self.cached.lock() {
                if let Some(payloads) = &*guard {
                    if payloads.timestamp.elapsed() < Duration::from_secs(15) {
                        return Ok(payloads.summary.clone());
                    }
                }
            }
        }

        let (summary, _, _) = self.refresh_cache_internal()?;
        Ok(summary)
    }

    pub fn fetch_sessions(&self, force_refresh: bool) -> Result<SessionsReport, String> {
        if !force_refresh {
            if let Ok(guard) = self.cached.lock() {
                if let Some(payloads) = &*guard {
                    if payloads.timestamp.elapsed() < Duration::from_secs(15) {
                        return Ok(payloads.sessions.clone());
                    }
                }
            }
        }

        let (_, sessions, _) = self.refresh_cache_internal()?;
        Ok(sessions)
    }

    pub fn fetch_analytics(&self, force_refresh: bool) -> Result<AnalyticsReport, String> {
        if !force_refresh {
            if let Ok(guard) = self.cached.lock() {
                if let Some(payloads) = &*guard {
                    if payloads.timestamp.elapsed() < Duration::from_secs(15) {
                        return Ok(payloads.analytics.clone());
                    }
                }
            }
        }

        let (_, _, analytics) = self.refresh_cache_internal()?;
        Ok(analytics)
    }
}

#[cfg(test)]
impl UsageService {
    pub fn from_report_for_test(report: &UnifiedReport) -> Self {
        Self {
            cached: Arc::new(Mutex::new(Some(CachedPayloads {
                summary: report.to_summary(),
                sessions: report.to_sessions_report(),
                analytics: report.to_analytics_report(),
                timestamp: Instant::now(),
            }))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cross_platform_binary_and_data_dir() {
        let bin_path = get_appdata_ccusage_path();
        let expected_name = ccusage_binary_name();
        assert_eq!(bin_path.file_name().unwrap().to_str().unwrap(), expected_name);
        assert!(bin_path.to_string_lossy().contains("aiusage"));
    }

    #[test]
    fn test_fetch_sessions_and_cache_latency() {
        let service = UsageService::new();
        if service.fetch_data(true).is_err() {
            // Skip live CLI latency check in offline/sandbox environments without ccusage
            return;
        }

        let start = Instant::now();
        let sessions = service.fetch_sessions(false).expect("Cached sessions fetch failed");
        let elapsed = start.elapsed();

        assert!(elapsed < Duration::from_millis(2), "Cache response time {:?} >= 2ms", elapsed);
        assert_eq!(sessions.total_sessions, sessions.sessions.len());
    }

    #[test]
    fn test_fetch_analytics_shared_cache_latency() {
        let service = UsageService::new();
        if service.fetch_data(true).is_err() {
            return;
        }

        let start = Instant::now();
        let analytics = service.fetch_analytics(false).expect("Cached analytics fetch failed");
        let elapsed = start.elapsed();

        assert!(elapsed < Duration::from_millis(2), "Analytics cache response {:?} >= 2ms", elapsed);
        assert!(analytics.agents.len() <= analytics.daily.len() + analytics.monthly.len() + analytics.sessions.len());
    }
}
