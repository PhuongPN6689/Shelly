use tokio::process::Command;
use std::process::Stdio;
use tokio::time::{timeout, Duration};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum VaultError {
    #[error("CLI execution failed: {0}")]
    ExecutionError(String),
    #[error("CLI timeout")]
    Timeout,
    #[error("Parse error: {0}")]
    ParseError(String),
    #[error("Not authenticated")]
    NotAuthenticated,
}

pub async fn execute_vault_cli(
    cmd: &str,
    args: &[&str],
    timeout_secs: u64,
) -> Result<String, VaultError> {
    let mut child = Command::new(cmd)
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| VaultError::ExecutionError(e.to_string()))?;

    let result = timeout(Duration::from_secs(timeout_secs), child.wait_with_output()).await;

    match result {
        Ok(Ok(output)) => {
            if output.status.success() {
                Ok(String::from_utf8_lossy(&output.stdout).to_string())
            } else {
                let err = String::from_utf8_lossy(&output.stderr).to_string();
                Err(VaultError::ExecutionError(err))
            }
        }
        Ok(Err(e)) => Err(VaultError::ExecutionError(e.to_string())),
        Err(_) => {
            let _ = child.kill().await;
            Err(VaultError::Timeout)
        }
    }
}
