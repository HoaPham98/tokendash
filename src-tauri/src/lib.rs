pub mod app_updater;
pub mod ccusage_service;
mod commands;
pub mod engine_updater;
mod model;
pub mod model_catalog;
pub mod web_server;

use app_updater::AppUpdateState;
use ccusage_service::UsageService;
use commands::{
    get_analytics_data, get_network_info, get_sessions_data, get_usage_data, refresh_usage_data,
    set_window_mode,
};
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_opener::OpenerExt;
use web_server::start_web_server;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let service = UsageService::new();
    let app_updater = AppUpdateState::new();
    let service_for_setup = service.clone();
    let app_updater_for_setup = app_updater.clone();
    let app_updater_for_menu = app_updater.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(service)
        .manage(app_updater)
        .setup(move |app| {
            let initial_version = ccusage_service::find_existing_ccusage_binary()
                .and_then(|p| ccusage_service::query_binary_version(&p))
                .unwrap_or_else(|| "auto-download".to_string());
            let version_label = format!("ccusage ({})", initial_version);
            let app_version_label = format!("TokenDash (v{})", env!("CARGO_PKG_VERSION"));

            let autostart_enabled = app.autolaunch().is_enabled().unwrap_or(false);

            let open_item = MenuItem::with_id(app, "open_dashboard", "Open Dashboard", true, None::<&str>)?;
            let sep1 = PredefinedMenuItem::separator(app)?;
            let autostart_item = CheckMenuItem::with_id(
                app,
                "autostart",
                "Start at Login",
                true,
                autostart_enabled,
                None::<&str>,
            )?;
            let app_update_item = MenuItem::with_id(app, "app_update", "Check for App Updates", true, None::<&str>)?;
            let app_version_item = MenuItem::with_id(app, "app_version", &app_version_label, false, None::<&str>)?;
            let sep2 = PredefinedMenuItem::separator(app)?;
            let update_item = MenuItem::with_id(app, "check_cli_updates", "Check CLI Updates", true, None::<&str>)?;
            let version_item = MenuItem::with_id(app, "cli_version", &version_label, false, None::<&str>)?;
            let sep3 = PredefinedMenuItem::separator(app)?;
            let exit_item = MenuItem::with_id(app, "exit", "Exit", true, None::<&str>)?;

            let menu = Menu::with_items(app, &[
                &open_item,
                &sep1,
                &autostart_item,
                &app_update_item,
                &app_version_item,
                &sep2,
                &update_item,
                &version_item,
                &sep3,
                &exit_item,
            ])?;

            app_updater_for_setup.attach_runtime(app.handle().clone(), app_update_item.clone());
            app_updater_for_setup.spawn_startup_check();
            start_web_server(service_for_setup.clone(), 3848, Some(app_updater_for_setup.clone()));

            let autostart_item_handle = autostart_item.clone();
            let version_item_handle = version_item.clone();

            let mut builder = TrayIconBuilder::new()
                .menu(&menu)
                .show_menu_on_left_click(false)
                .tooltip("TokenDash Daemon (:3848)")
                .on_menu_event(move |app, event| {
                    match event.id().as_ref() {
                        "open_dashboard" => {
                            let _ = app.opener().open_url("http://127.0.0.1:3848", None::<&str>);
                        }
                        "autostart" => {
                            let manager = app.autolaunch();
                            let currently_enabled = manager.is_enabled().unwrap_or(false);
                            let res = if currently_enabled {
                                manager.disable()
                            } else {
                                manager.enable()
                            };
                            match res {
                                Ok(_) => {
                                    let _ = autostart_item_handle.set_checked(!currently_enabled);
                                }
                                Err(e) => {
                                    eprintln!("Failed to toggle autostart: {}", e);
                                    let _ = autostart_item_handle.set_checked(currently_enabled);
                                }
                            }
                        }
                        "app_update" => {
                            let updater = app_updater_for_menu.clone();
                            std::thread::spawn(move || {
                                let current = updater.current_status();
                                let available = if current.update_available {
                                    true
                                } else {
                                    updater.check_for_updates().update_available
                                };
                                if available {
                                    println!("Installing TokenDash app update...");
                                    match updater.install_update() {
                                        Ok(ver) => {
                                            println!("Installed TokenDash v{}, restarting...", ver);
                                            updater.schedule_restart(500);
                                        }
                                        Err(e) => eprintln!("Failed to install TokenDash update: {}", e),
                                    }
                                } else {
                                    println!("TokenDash is already up to date.");
                                }
                            });
                        }
                        "check_cli_updates" => {
                            let ver_item = version_item_handle.clone();
                            std::thread::spawn(move || {
                                println!("Checking for CLI updates...");
                                let status = engine_updater::check_engine_status();
                                if status.update_available {
                                    if let Some(latest) = &status.latest_version {
                                        println!("New ccusage version {} available. Updating...", latest);
                                        match engine_updater::perform_engine_update() {
                                            Ok(ver) => {
                                                println!("Successfully updated ccusage engine to {}", ver);
                                                let _ = ver_item.set_text(format!("ccusage ({})", ver));
                                            }
                                            Err(e) => eprintln!("Failed to update ccusage engine: {}", e),
                                        }
                                    }
                                } else {
                                    println!("ccusage CLI engine is already up-to-date: {:?}", status.current_version);
                                }
                            });
                        }
                        "exit" => {
                            app.exit(0);
                        }
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        let app = tray.app_handle();
                        let _ = app.opener().open_url("http://127.0.0.1:3848", None::<&str>);
                    }
                });

            if let Some(icon) = app.default_window_icon() {
                builder = builder.icon(icon.clone());
            }

            builder.build(app)?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_usage_data,
            refresh_usage_data,
            get_sessions_data,
            get_analytics_data,
            get_network_info,
            set_window_mode
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
