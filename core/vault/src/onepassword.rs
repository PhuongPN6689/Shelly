use crate::executor::{execute_vault_cli, VaultError};

pub async fn read_1password_secret(secret_ref: &str) -> Result<String, VaultError> {
    // Command: op read <secret_ref>
    // Example ref: op://vault/item/password
    let output = execute_vault_cli("op", &["read", secret_ref], 10).await?;
    
    Ok(output.trim().to_string())
}
