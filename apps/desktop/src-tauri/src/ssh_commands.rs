// Tauri Commands for SSH Session Management
// Bridge between frontend and core/ssh crate.

use crate::AppState;
use serde::{Deserialize, Serialize};
use shelly_ssh::session::{AuthMethod, SshConfig};
use tauri::{State, Emitter};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ConnectRequest {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth_type: String,
    pub password: Option<String>,
    pub key_path: Option<String>,
    pub key_passphrase: Option<String>,
    pub vault_ref: Option<String>,
    pub tab_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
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
        "vault" => {
            let v_ref = request.vault_ref.ok_or("Vault reference missing".to_string())?;
            let password = if v_ref.starts_with("bw:") {
                shelly_vault::bitwarden::get_bitwarden_item(&v_ref[3..])
                    .await
                    .map_err(|e| e.to_string())?
            } else if v_ref.starts_with("1pw:") {
                shelly_vault::onepassword::read_1password_secret(&v_ref[4..])
                    .await
                    .map_err(|e| e.to_string())?
            } else {
                return Err("Invalid vault reference format. Use 'bw:ID' or '1pw:ID'".to_string());
            };
            AuthMethod::Password(password)
        }
        _ => return Err("Invalid auth type. Use 'password', 'key', or 'vault'".to_string()),
    };

    let config = SshConfig {
        host: request.host,
        port: request.port,
        username: request.username,
        auth,
    };

    // TRACING: Log the connection attempt
    println!("🐚 [SSH] Connecting to {}:{} as {}", config.host, config.port, config.username);

    // Create a temporary clone of the manager handle to avoid long-held locks
    let app_handle = state.app_handle.clone();
    // Create/Connect session - SessionManager handles its own granular locking
    let (session_id, mut output_rx) = match state.session_manager.create_session(config).await {
        Ok(res) => res,
        Err(e) => {
            println!("❌ [SSH] Connection failed: {}", e);
            return Ok(ConnectResponse {
                session_id: String::new(),
                success: false,
                error: Some(e.to_string()),
            });
        }
    };

    let sid = session_id.to_string();
    let tid = request.tab_id;
    println!("✅ [SSH] Connection established: {}", sid);

    // Spawn background task: pipe SSH output -> Tauri event -> Frontend
    tokio::spawn(async move {
        println!("🚀 [SSH] Starting output stream for session {} (tab {})", sid, tid);
        let event_name = format!("ssh-output-{}", tid);
        while let Some(data) = output_rx.recv().await {
            println!("📤 [SSH] Emitting data to {} ({} bytes)", event_name, data.len());
            let text = String::from_utf8_lossy(&data).to_string();
            let _ = app_handle.emit(&event_name, serde_json::json!({
                "sessionId": sid,
                "data": text,
            }));
        }
        println!("🔌 [SSH] Output stream closed for session {}", sid);
    });

    Ok(ConnectResponse {
        session_id: session_id.to_string(),
        success: true,
        error: None,
    })
}

#[tauri::command]
pub async fn ssh_disconnect(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<bool, String> {
    let id = Uuid::parse_str(&session_id).map_err(|e| e.to_string())?;
    state.session_manager.close_session(&id).await.map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
pub async fn ssh_send_data(
    state: State<'_, AppState>,
    session_id: String,
    data: String,
) -> Result<bool, String> {
    let id = Uuid::parse_str(&session_id).map_err(|e| e.to_string())?;
    state.session_manager.send_to_session(&id, data.as_bytes()).await.map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
pub async fn ssh_resize(
    state: State<'_, AppState>,
    session_id: String,
    cols: u32,
    rows: u32,
) -> Result<bool, String> {
    let id = Uuid::parse_str(&session_id).map_err(|e| e.to_string())?;
    state.session_manager.resize_session(&id, cols, rows).await.map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
pub async fn ssh_list_sessions(
    state: State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let sessions = state.session_manager.list_sessions().await;
    Ok(sessions.into_iter().map(|id| id.to_string()).collect())
}

#[tauri::command]
pub async fn sftp_list_dir(
    state: State<'_, AppState>,
    session_id: String,
    path: String,
) -> Result<Vec<shelly_ssh::sftp::SftpFileItem>, String> {
    let id = Uuid::parse_str(&session_id).map_err(|e| e.to_string())?;
    state.session_manager.sftp_list_dir(&id, &path).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn sftp_get_home(
    state: State<'_, AppState>,
    session_id: String,
) -> Result<String, String> {
    let id = Uuid::parse_str(&session_id).map_err(|e| e.to_string())?;
    state.session_manager.sftp_get_home(&id).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn ssh_broadcast_data(
    state: State<'_, AppState>,
    session_ids: Vec<String>,
    data: String,
) -> Result<shelly_ssh::multiplexer::BroadcastResult, String> {
    let ids: Vec<Uuid> = session_ids.into_iter().filter_map(|s| Uuid::parse_str(&s).ok()).collect();
    Ok(state.session_manager.broadcast_data(ids, data.as_bytes()).await)
}

#[tauri::command]
pub async fn ssh_broadcast_resize(
    state: State<'_, AppState>,
    session_ids: Vec<String>,
    cols: u32,
    rows: u32,
) -> Result<shelly_ssh::multiplexer::BroadcastResult, String> {
    let ids: Vec<Uuid> = session_ids.into_iter().filter_map(|s| Uuid::parse_str(&s).ok()).collect();
    Ok(state.session_manager.broadcast_resize(ids, cols, rows).await)
}

#[tauri::command]
pub async fn ssh_start_tunnel(
    state: State<'_, AppState>,
    session_id: String,
    local_port: u16,
    remote_host: String,
    remote_port: u16,
) -> Result<String, String> {
    let id = Uuid::parse_str(&session_id).map_err(|e| e.to_string())?;
    let config = shelly_ssh::tunnel::TunnelConfig {
        id: Uuid::new_v4(),
        direction: shelly_ssh::tunnel::TunnelDirection::Local,
        local_host: "127.0.0.1".to_string(),
        local_port,
        remote_host,
        remote_port,
    };
    state.session_manager
        .start_session_tunnel(&id, config)
        .await
        .map(|tid| tid.to_string())
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn ssh_stop_tunnel(
    state: State<'_, AppState>,
    session_id: String,
    tunnel_id: String,
) -> Result<bool, String> {
    let sid = Uuid::parse_str(&session_id).map_err(|e| e.to_string())?;
    let tid = Uuid::parse_str(&tunnel_id).map_err(|e| e.to_string())?;
    state.session_manager.stop_session_tunnel(&sid, &tid).await.map_err(|e| e.to_string())?;
    Ok(true)
}
