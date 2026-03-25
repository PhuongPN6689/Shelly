// Tauri Commands for Host Management
// Bridge between frontend and core/db crate.

use crate::AppState;
use shelly_db::hosts::{CreateHostRequest, Host, UpdateHostRequest};
use tauri::State;

#[tauri::command]
pub async fn get_hosts(
    state: State<'_, AppState>,
    tag: Option<String>,
) -> Result<Vec<Host>, String> {
    state
        .db
        .list_hosts(tag.as_deref())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn create_host(
    state: State<'_, AppState>,
    name: String,
    ip: String,
    port: Option<i64>,
    username: Option<String>,
    auth_type: String,
    password: Option<String>,
    private_key: Option<String>,
    vault_ref: Option<String>,
    tags: Option<Vec<String>>,
    notes: Option<String>,
) -> Result<Host, String> {
    let req = CreateHostRequest {
        name,
        ip,
        port,
        username,
        auth_type,
        password_encrypted: password,
        private_key_encrypted: private_key,
        vault_ref,
        tags,
        notes,
    };
    state.db.create_host(req).await.map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn update_host(
    state: State<'_, AppState>,
    id: String,
    name: Option<String>,
    ip: Option<String>,
    port: Option<i64>,
    username: Option<String>,
    auth_type: Option<String>,
    password: Option<String>,
    private_key: Option<String>,
    vault_ref: Option<String>,
    tags: Option<Vec<String>>,
    notes: Option<String>,
) -> Result<Host, String> {
    let req = UpdateHostRequest {
        name,
        ip,
        port,
        username,
        auth_type,
        password_encrypted: password,
        private_key_encrypted: private_key,
        vault_ref,
        tags,
        notes,
    };
    state
        .db
        .update_host(&id, req)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn delete_host(
    state: State<'_, AppState>,
    id: String,
) -> Result<bool, String> {
    state
        .db
        .delete_host(&id)
        .await
        .map_err(|e| e.to_string())?;
    Ok(true)
}

#[tauri::command]
pub async fn search_hosts(
    state: State<'_, AppState>,
    query: String,
) -> Result<Vec<Host>, String> {
    state
        .db
        .search_hosts(&query)
        .await
        .map_err(|e| e.to_string())
}
