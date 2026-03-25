// Shelly Desktop — Tauri Application Entry Point
// Registers all Tauri commands and initializes state.

mod ssh_commands;
mod host_commands;
mod vault_commands;
mod sync_commands;

use shelly_db::Database;
use shelly_ssh::session::SessionManager;
use tauri::Manager;

/// Shared application state accessible from Tauri commands
pub struct AppState {
    pub db: Database,
    pub session_manager: SessionManager,
    pub app_handle: tauri::AppHandle,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Initialize database in app data directory
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let app_dir = app_handle
                    .path()
                    .app_data_dir()
                    .expect("Failed to get app data dir");
                std::fs::create_dir_all(&app_dir).ok();
                let db_path = app_dir.join("shelly.db");
                let db_url = format!("sqlite:{}?mode=rwc", db_path.display());

                match Database::new(&db_url).await {
                    Ok(db) => {
                        let state = AppState {
                            db,
                            session_manager: SessionManager::new(),
                            app_handle: app_handle.clone(),
                        };
                        app_handle.manage(state);
                        tracing::info!("Database initialized at {}", db_path.display());
                    }
                    Err(e) => {
                        tracing::error!("Failed to initialize database: {}", e);
                    }
                }
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Host management
            host_commands::get_hosts,
            host_commands::create_host,
            host_commands::update_host,
            host_commands::delete_host,
            host_commands::search_hosts,
            // SSH session management
            ssh_commands::ssh_connect,
            ssh_commands::ssh_disconnect,
            ssh_commands::ssh_send_data,
            ssh_commands::ssh_resize,
            ssh_commands::ssh_list_sessions,
            ssh_commands::sftp_list_dir,
            ssh_commands::sftp_get_home,
            ssh_commands::ssh_broadcast_data,
            ssh_commands::ssh_broadcast_resize,
            ssh_commands::ssh_start_tunnel,
            ssh_commands::ssh_stop_tunnel,
            vault_commands::vault_get_bw_item,
            vault_commands::vault_get_1pw_item,
            sync_commands::sync_git_push,
            sync_commands::sync_git_pull,
            // Utility
            greet,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! Welcome to Shelly SSH Client.", name)
}
