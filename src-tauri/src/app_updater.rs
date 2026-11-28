use crate::engine_updater::now_timestamp;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::menu::MenuItem;
use tauri::{AppHandle, Wry};
use tauri_plugin_updater::UpdaterExt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppUpdateStatus {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub downloading: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_checked: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppUpdateResult {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub updated_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AvailableUpdateInfo {
    pub version: String,
    pub body: Option<String>,
}

struct AppUpdaterRuntime {
    app_handle: AppHandle,
    update_item: MenuItem<Wry>,
}

struct AppUpdateInner {
    status: Mutex<AppUpdateStatus>,
    install_lock: Mutex<()>,
    runtime: Mutex<Option<AppUpdaterRuntime>>,
}

#[derive(Clone)]
pub struct AppUpdateState {
    inner: Arc<AppUpdateInner>,
}

impl Default for AppUpdateState {
    fn default() -> Self {
        Self::new()
    }
}

pub fn format_tray_label(status: &AppUpdateStatus) -> String {
    if status.downloading {
        return "Downloading App Update...".to_string();
    }
    if status.update_available {
        if let Some(ref version) = status.latest_version {
            let trimmed = version.trim().trim_start_matches('v');
            if !trimmed.is_empty() {
                return format!("Update TokenDash (v{})", trimmed);
            }
        }
    }
    "Check for App Updates".to_string()
}

impl AppUpdateState {
    pub fn new() -> Self {
        Self::with_version(env!("CARGO_PKG_VERSION"))
    }

    pub fn with_version(current_version: impl Into<String>) -> Self {
        let current_version = current_version.into();
        Self {
            inner: Arc::new(AppUpdateInner {
                status: Mutex::new(AppUpdateStatus {
                    current_version,
                    latest_version: None,
                    update_available: false,
                    downloading: false,
                    body: None,
                    last_checked: None,
                    error: None,
                }),
                install_lock: Mutex::new(()),
                runtime: Mutex::new(None),
            }),
        }
    }

    pub fn attach_runtime(&self, app_handle: AppHandle, update_item: MenuItem<Wry>) {
        if let Ok(mut rt) = self.inner.runtime.lock() {
            *rt = Some(AppUpdaterRuntime {
                app_handle,
                update_item,
            });
        }
        let status = self.current_status();
        self.sync_tray_label(&status);
    }

    pub fn current_status(&self) -> AppUpdateStatus {
        self.inner
            .status
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_else(|poisoned| poisoned.into_inner().clone())
    }

    fn sync_tray_label(&self, status: &AppUpdateStatus) {
        let label = format_tray_label(status);
        if let Ok(rt) = self.inner.runtime.lock() {
            if let Some(ref runtime) = *rt {
                let _ = runtime.update_item.set_text(label);
            }
        }
    }

    pub fn apply_check_result(
        &self,
        result: Result<Option<AvailableUpdateInfo>, String>,
        checked_at: String,
    ) -> AppUpdateStatus {
        let updated = {
            let mut status = self
                .inner
                .status
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            status.last_checked = Some(checked_at);
            match result {
                Ok(Some(info)) => {
                    status.latest_version = Some(info.version);
                    status.update_available = true;
                    status.body = info.body;
                    status.error = None;
                }
                Ok(None) => {
                    status.latest_version = Some(status.current_version.clone());
                    status.update_available = false;
                    status.body = None;
                    status.error = None;
                }
                Err(err) => {
                    status.error = Some(err);
                }
            }
            status.clone()
        };
        self.sync_tray_label(&updated);
        updated
    }

    fn set_downloading(&self, downloading: bool, error: Option<String>) -> AppUpdateStatus {
        let updated = {
            let mut status = self
                .inner
                .status
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            status.downloading = downloading;
            status.error = error;
            status.clone()
        };
        self.sync_tray_label(&updated);
        updated
    }

    fn app_handle(&self) -> Option<AppHandle> {
        self.inner
            .runtime
            .lock()
            .ok()
            .and_then(|rt| rt.as_ref().map(|r| r.app_handle.clone()))
    }

    pub fn check_for_updates(&self) -> AppUpdateStatus {
        let Some(app_handle) = self.app_handle() else {
            return self.apply_check_result(
                Err("App updater runtime is not attached.".to_string()),
                now_timestamp(),
            );
        };

        let result = tauri::async_runtime::block_on(async move {
            let updater = app_handle
                .updater_builder()
                .build()
                .map_err(|e| format!("Failed to initialize updater: {}", e))?;
            let update = updater
                .check()
                .await
                .map_err(|e| format!("Failed to check for updates: {}", e))?;
            Ok(update.map(|u| AvailableUpdateInfo {
                version: u.version,
                body: u.body,
            }))
        });

        self.apply_check_result(result, now_timestamp())
    }

    pub fn install_update(&self) -> Result<String, String> {
        let Ok(_guard) = self.inner.install_lock.try_lock() else {
            return Err("An app update is already in progress.".to_string());
        };

        let Some(app_handle) = self.app_handle() else {
            let msg = "App updater runtime is not attached.".to_string();
            self.set_downloading(false, Some(msg.clone()));
            return Err(msg);
        };

        self.set_downloading(true, None);

        let result: Result<String, String> = tauri::async_runtime::block_on(async move {
            let updater = app_handle
                .updater_builder()
                .build()
                .map_err(|e| format!("Failed to initialize updater: {}", e))?;
            let maybe_update = updater
                .check()
                .await
                .map_err(|e| format!("Failed to check for updates: {}", e))?;
            let Some(update) = maybe_update else {
                return Err("TokenDash is already up to date.".to_string());
            };

            let target_version = update.version.clone();
            update
                .download_and_install(|_chunk_len, _content_len| {}, || {})
                .await
                .map_err(|e| format!("Failed to download or install update: {}", e))?;

            Ok(target_version)
        });

        match result {
            Ok(version) => {
                let updated = {
                    let mut status = self
                        .inner
                        .status
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    status.downloading = false;
                    status.update_available = false;
                    status.latest_version = Some(version.clone());
                    status.last_checked = Some(now_timestamp());
                    status.error = None;
                    status.clone()
                };
                self.sync_tray_label(&updated);
                Ok(version)
            }
            Err(err) => {
                self.set_downloading(false, Some(err.clone()));
                Err(err)
            }
        }
    }

    pub fn schedule_restart(&self, delay_ms: u64) {
        if let Some(app_handle) = self.app_handle() {
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(delay_ms));
                app_handle.restart();
            });
        }
    }

    pub fn spawn_startup_check(&self) {
        let state = self.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(5));
            let status = state.check_for_updates();
            if status.update_available {
                println!(
                    "TokenDash update available: v{}",
                    status.latest_version.as_deref().unwrap_or("unknown")
                );
            } else if let Some(err) = status.error {
                eprintln!("Startup TokenDash update check skipped/failed: {}", err);
            } else {
                println!(
                    "TokenDash v{} is up to date.",
                    status.current_version
                );
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_app_update_status_serialization() {
        let minimal = AppUpdateStatus {
            current_version: "0.1.0".to_string(),
            latest_version: None,
            update_available: false,
            downloading: false,
            body: None,
            last_checked: None,
            error: None,
        };
        let json = serde_json::to_string(&minimal).expect("serialize minimal status");
        assert!(!json.contains("\"body\""));
        assert!(!json.contains("\"last_checked\""));
        assert!(!json.contains("\"error\""));

        let decoded: AppUpdateStatus = serde_json::from_str(&json).expect("deserialize status");
        assert_eq!(decoded, minimal);
    }

    #[test]
    fn test_tray_label_formatting() {
        let mut status = AppUpdateStatus {
            current_version: "0.1.0".to_string(),
            latest_version: None,
            update_available: false,
            downloading: false,
            body: None,
            last_checked: None,
            error: None,
        };
        assert_eq!(format_tray_label(&status), "Check for App Updates");

        status.update_available = true;
        status.latest_version = Some("v0.2.0".to_string());
        assert_eq!(format_tray_label(&status), "Update TokenDash (v0.2.0)");

        status.latest_version = Some("0.3.0".to_string());
        assert_eq!(format_tray_label(&status), "Update TokenDash (v0.3.0)");

        status.downloading = true;
        assert_eq!(format_tray_label(&status), "Downloading App Update...");
    }

    #[test]
    fn test_state_transitions_without_runtime() {
        let state = AppUpdateState::with_version("0.1.0");
        assert!(!state.current_status().update_available);

        let updated = state.apply_check_result(
            Ok(Some(AvailableUpdateInfo {
                version: "0.2.0".to_string(),
                body: Some("Bug fixes and improvements".to_string()),
            })),
            "1700000000".to_string(),
        );
        assert!(updated.update_available);
        assert_eq!(updated.latest_version.as_deref(), Some("0.2.0"));
        assert_eq!(
            updated.body.as_deref(),
            Some("Bug fixes and improvements")
        );
        assert_eq!(updated.error, None);

        let up_to_date = state.apply_check_result(Ok(None), "1700000100".to_string());
        assert!(!up_to_date.update_available);
        assert_eq!(up_to_date.latest_version.as_deref(), Some("0.1.0"));
        assert_eq!(up_to_date.body, None);

        let errored = state.apply_check_result(
            Err("network timeout".to_string()),
            "1700000200".to_string(),
        );
        assert_eq!(errored.error.as_deref(), Some("network timeout"));

        // Without an attached Tauri AppHandle, install_update fails gracefully.
        let install_err = state.install_update().expect_err("expected runtime error");
        assert!(install_err.contains("not attached"));
        assert!(!state.current_status().downloading);
    }
}
