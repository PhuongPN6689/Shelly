// Vault integration commands

#[tauri::command]
pub async fn vault_get_bw_item(
    id: String,
) -> Result<String, String> {
    shelly_vault::bitwarden::get_bitwarden_item(&id)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn vault_get_1pw_item(
    id: String,
) -> Result<String, String> {
    shelly_vault::onepassword::read_1password_secret(&id)
        .await
        .map_err(|e| e.to_string())
}

