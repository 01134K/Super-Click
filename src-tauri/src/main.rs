// Prevents an extra console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod apps;
mod config_store;
mod hud;
mod input;
mod login;
mod permissions;
mod ring;
mod tray;

use super_click_core::Config;
use tauri::{Manager, WindowEvent};

pub const SETTINGS_WINDOW: &str = "settings";

#[tauri::command]
fn accessibility_status() -> bool {
    permissions::is_trusted()
}

#[tauri::command]
fn request_accessibility() {
    permissions::request();
}

#[tauri::command]
fn get_config() -> Config {
    (*config_store::current()).clone()
}

#[tauri::command]
fn save_config(app: tauri::AppHandle, config: Config) -> Result<Config, String> {
    let previous = config_store::current();
    let saved = config_store::update(&app, config)?;
    if saved.launch_at_login != previous.launch_at_login {
        login::set(saved.launch_at_login).map_err(|e| format!("launch at login: {e}"))?;
    }
    Ok((*saved).clone())
}

#[tauri::command]
fn reset_config(app: tauri::AppHandle) -> Result<Config, String> {
    // Keep the choices that are not about the ring itself.
    let current = config_store::current();
    let defaults = Config {
        language: current.language,
        launch_at_login: current.launch_at_login,
        ..Config::default()
    };
    save_config(app, defaults)
}

#[tauri::command]
fn list_apps() -> Vec<apps::AppEntry> {
    apps::list()
}

/// Names and icons of the given apps, for the app picker.
#[tauri::command]
async fn app_entries(paths: Vec<String>) -> Vec<apps::AppEntry> {
    apps::entries(&paths)
}

/// Waits a few seconds for the user to press the mouse button that should
/// open the ring, and returns its number (`None` if nothing was pressed).
#[tauri::command]
async fn record_button() -> Option<u32> {
    #[cfg(target_os = "macos")]
    {
        tauri::async_runtime::spawn_blocking(|| {
            super_click_macos::event_tap::record_button(std::time::Duration::from_secs(6))
        })
        .await
        .ok()
        .flatten()
    }
    #[cfg(not(target_os = "macos"))]
    None
}

/// Shows the Open panel for the "open file" action.
#[tauri::command]
async fn choose_file(app: tauri::AppHandle) -> Option<String> {
    #[cfg(target_os = "macos")]
    {
        let (tx, rx) = std::sync::mpsc::channel();
        app.run_on_main_thread(move || {
            let _ = tx.send(super_click_macos::files::choose_file_or_folder());
        })
        .ok()?;
        rx.recv().ok().flatten()
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = app;
        None
    }
}

pub fn show_settings(app: &tauri::AppHandle) {
    if let Some(window) = app.get_webview_window(SETTINGS_WINDOW) {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // Live in the menu bar only (Info.plist also sets LSUIElement).
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            config_store::init(app.handle());
            if config_store::current().launch_at_login {
                // Refresh the agent in case the app moved since it was enabled.
                if let Err(e) = login::set(true) {
                    eprintln!("launch at login: {e}");
                }
            }
            tray::create(app.handle())?;
            hud::init(app.handle());
            ring::init(app.handle());
            input::start(app.handle());

            if !permissions::is_trusted() {
                show_settings(app.handle());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing the settings window only hides it; the app keeps running.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            accessibility_status,
            request_accessibility,
            get_config,
            save_config,
            reset_config,
            list_apps,
            app_entries,
            choose_file,
            record_button
        ])
        .run(tauri::generate_context!())
        .expect("error while running Super-Click");
}
