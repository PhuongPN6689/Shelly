// Tauri Commands for SSH Session Management
// Bridge between frontend and core/ssh crate.

use crate::AppState;
use serde::{Deserialize, Serialize};
use shelly_ssh::session::{AuthMethod, SshConfig};
use tauri::State;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct ConnectRequest {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth_type: String,
    pub password: Option<String>,
    pub key_path: Option<String>,
    pub key_passphrase: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ConnectResponse {
    pub session_id: String,
    pub success: bool,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SessionInfo {
    pub id: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub is_connected: bool,
}

#[tauri::command]
pub async fn ssh_connect(
    state: State<'_, AppState>,
    request: ConnectRequest,
) -> Result<ConnectResponse, String> {
    let auth = match request.auth_type.as_str() {
        "password" => AuthMethod::Password(
            request.password.unwrap_or_default(),
        ),
        "key" => AuthMethod::PrivateKey {
            key_path: request.key_path.unwrap_or_default(),
            passphrase: request.key_passphrase,
        },
        _ => return Err("Invalid auth type. Use 'password' or 'key'".to_string()),
    };

    let config = SshConfig {
        host: request.host,
        port: request.port,
        username: request.username,
        auth,
    };

    let manager = state.session_manager.lock().await;
    match manager.create_session(config).await {
        Ok((session_id, _output_rx)) => {
            // TODO: Spawn a task to stream output_rx to frontend via Tauri events
            Ok(ConnectResponse {
                session_id: session_id.to_string(),
                success: true,
                error: None,
            })
        }
        Err(e) => Ok(ConnectResponse {
            session_id: String::new(),
            success: false,
            error: Some(e.to_string()),
        }),
    }
}

#[tauri::command]
pub async fn ssh_disconnect(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<bool, String> {
    let uuid = Uuid::parse_str(&session_id)
        .map_err(|e| format!("Invalid session ID: {}", e))?;
    let manager = state.session_manager.lock().await;
    manager.close_session(&uuid).await.map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
pub async fn ssh_send_data(
    state: State<'_, AppState>,
    session_id: String,
    data: String,
) -> Result<bool, String> {
    let uuid = Uuid::parse_str(&session_id)
        .map_err(|e| format!("Invalid session ID: {}", e))?;
    let manager = state.session_manager.lock().await;
    manager
        .send_to_session(&uuid, data.as_bytes())
        .await
        .map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
pub async fn ssh_resize(
    state: State<'_, AppState>,
    session_id: String,
    cols: u32,
    rows: u32,
) -> Result<bool, String> {
    let uuid = Uuid::parse_str(&session_id)
        .map_err(|e| format!("Invalid session ID: {}", e))?;
    let manager = state.session_manager.lock().await;
    manager
        .resize_session(&uuid, cols, rows)
        .await
        .map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
pub async fn ssh_list_sessions(
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let manager = state.session_manager.lock().await;
    let ids = manager.list_sessions().await;
    Ok(ids.iter().map(|id| id.to_string()).collect())
}
