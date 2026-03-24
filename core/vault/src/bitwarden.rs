use crate::executor::{execute_vault_cli, VaultError};
use serde_json::Value;

pub async fn get_bitwarden_item(id: &str) -> Result<String, VaultError> {
    // Command: bw get item <id>
    let output = execute_vault_cli("bw", &["get", "item", id], 10).await?;
    
    let json: Value = serde_json::from_str(&output)
        .map_err(|e| VaultError::ParseError(e.to_string()))?;
        
    // Extract password from login object
    json["login"]["password"]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| VaultError::ParseError("Password not found in BW item".to_string()))
}
