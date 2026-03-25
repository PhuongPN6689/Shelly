use russh_sftp::client::SftpSession;
use russh::Channel;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct SftpFileItem {
    pub name: String,
    pub size: u64,
    pub is_dir: bool,
    pub permissions: u32,
    pub modify_time: u64,
}

pub struct SftpManager {
    session: SftpSession,
}

impl SftpManager {
    pub async fn new(channel: Channel<russh::client::Msg>) -> Result<Self, String> {
        let stream = channel.into_stream();
        let session = SftpSession::new(stream).await.map_err(|e| e.to_string())?;
        Ok(Self { session })
    }

    pub async fn get_home(&self, username: &str) -> Result<String, String> {
        println!("🔍 [SFTP] Detecting home for user: {}", username);

        // Strategy 1: Construct /home/{username} and check if it exists
        // (This is explicitly what the user wants)
        let fallback = format!("/home/{}", username);
        if self.session.metadata(&fallback).await.is_ok() {
            println!("💡 [SFTP] Found explicit home path: {}", fallback);
            return Ok(fallback);
        }

        // Strategy 2: RealPath "" (Standard SFTP home)
        if let Ok(path) = self.session.canonicalize("").await {
            println!("🔍 [SFTP] canonicalize(\"\") returned: {}", path);
            if path != "/" && !path.is_empty() {
                return Ok(path);
            }
        }

        // Strategy 3: RealPath "." (Current working directory)
        if let Ok(path) = self.session.canonicalize(".").await {
            println!("🔍 [SFTP] canonicalize(\".\") returned: {}", path);
            if path != "/" && !path.is_empty() {
                return Ok(path);
            }
        }

        // Strategy 4: RealPath "~" (Common extension)
        if let Ok(path) = self.session.canonicalize("~").await {
            println!("🔍 [SFTP] canonicalize(\"~\") returned: {}", path);
            if path != "/" && !path.is_empty() {
                return Ok(path);
            }
        }

        println!("⚠️ [SFTP] No non-root home detected, falling back to /");
        Ok("/".to_string())
    }

    pub async fn list_dir(&self, path: &str) -> Result<Vec<SftpFileItem>, String> {
        let mut entries = self.session.read_dir(path).await.map_err(|e| e.to_string())?;
        let mut result = Vec::new();

        while let Some(entry) = entries.next() {
            let name = entry.file_name();
            let attrs = entry.metadata();
            
            result.push(SftpFileItem {
                name: name,
                size: attrs.len(),
                is_dir: attrs.is_dir(),
                permissions: attrs.permissions.unwrap_or(0),
                modify_time: attrs.mtime.unwrap_or(0) as u64,
            });
        }

        Ok(result)
    }
}
