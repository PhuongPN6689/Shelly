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
