use crate::ccusage_service::UsageService;
use crate::model::{AnalyticsReport, DashboardSummary, SessionsReport};
use crate::web_server::get_local_ip;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub async fn get_usage_data(service: State<'_, UsageService>) -> Result<DashboardSummary, String> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.fetch_data(false))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn refresh_usage_data(service: State<'_, UsageService>) -> Result<DashboardSummary, String> {
    let service = service.inner().clone();
    tauri::async_runtime::spawn_blocking(move || service.fetch_data(true))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_sessions_data(
    service: State<'_, UsageService>,
    force: Option<bool>,
) -> Result<SessionsReport, String> {
    let service = service.inner().clone();
    let force_refresh = force.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || service.fetch_sessions(force_refresh))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn get_analytics_data(
    service: State<'_, UsageService>,
    force: Option<bool>,
) -> Result<AnalyticsReport, String> {
    let service = service.inner().clone();
    let force_refresh = force.unwrap_or(false);
    tauri::async_runtime::spawn_blocking(move || service.fetch_analytics(force_refresh))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn get_network_info() -> Result<serde_json::Value, String> {
    let ip = get_local_ip();
    let port = 3848;
    Ok(serde_json::json!({
        "ip": ip,
        "port": port,
        "url": format!("http://{}:{}", ip, port)
    }))
}

#[tauri::command]
pub fn set_window_mode(app: AppHandle, mode: String) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("main") {
        if mode == "widget" {
            let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize {
                width: 680.0,
                height: 340.0,
            }));
            let _ = window.set_always_on_top(true);
        } else {
            let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize {
                width: 1040.0,
                height: 720.0,
            }));
            let _ = window.set_always_on_top(false);
            let _ = window.center();
        }
    }
    Ok(())
}
