// SSH Session Manager
// Manages SSH connections using russh, handles authentication,
// channel creation, and data streaming to/from the terminal.

use russh::client::{Msg, Handler, Session};
use russh::Channel;
use russh_keys::load_secret_key;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use uuid::Uuid;
use thiserror::Error;
use serde::{Deserialize, Serialize};
use russh::Disconnect;
use russh::ChannelId;

#[derive(Error, Debug)]
pub enum SshError {
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("Authentication failed: {0}")]
    AuthFailed(String),
    #[error("Channel error: {0}")]
    ChannelError(String),
    #[error("Session not found: {0}")]
    SessionNotFound(String),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("SSH error: {0}")]
    RusshError(#[from] russh::Error),
}

/// Authentication method for SSH connections
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AuthMethod {
    Password(String),
    PrivateKey {
        key_path: String,
        passphrase: Option<String>,
    },
    VaultRef(String),
}

/// Configuration for an SSH connection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SshConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub auth: AuthMethod,
}

/// Represents an active SSH session with its terminal channel
pub struct SshSession {
    pub id: Uuid,
    pub config: SshConfig,
    handle: Option<russh::client::Handle<SshClientHandler>>,
    channel: Option<Channel<Msg>>,
    /// Sender for outgoing data (terminal output → frontend)
    output_tx: mpsc::UnboundedSender<Vec<u8>>,
    /// Whether the session is currently active
    pub is_connected: bool,
}

/// Handler for russh client events
struct SshClientHandler {
    output_tx: mpsc::UnboundedSender<Vec<u8>>,
}

#[async_trait::async_trait]
impl russh::client::Handler for SshClientHandler {
    type Error = SshError;

    async fn check_server_key(
        &mut self,
        _server_public_key: &russh_keys::PublicKey,
    ) -> Result<bool, Self::Error> {
        Ok(true)
    }

    async fn data(
        &mut self,
        _channel: ChannelId,
        data: &[u8],
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        let _ = self.output_tx.send(data.to_vec());
        Ok(())
    }

    async fn extended_data(
        &mut self,
        _channel: ChannelId,
        _ext: u32,
        data: &[u8],
        _session: &mut Session,
    ) -> Result<(), Self::Error> {
        let _ = self.output_tx.send(data.to_vec());
        Ok(())
    }
}

impl SshSession {
    /// Create a new SSH session (not yet connected)
    pub fn new(config: SshConfig, output_tx: mpsc::UnboundedSender<Vec<u8>>) -> Self {
        Self {
            id: Uuid::new_v4(),
            config,
            handle: None,
            channel: None,
            output_tx,
            is_connected: false,
        }
    }

    /// Connect to the remote host and authenticate
    pub async fn connect(&mut self) -> Result<(), SshError> {
        let ssh_config = russh::client::Config::default();
        let handler = SshClientHandler {
            output_tx: self.output_tx.clone(),
        };

        let mut handle = russh::client::connect(
            Arc::new(ssh_config),
            (self.config.host.as_str(), self.config.port),
            handler,
        )
        .await
        .map_err(|e| SshError::ConnectionFailed(e.to_string()))?;

        // Authenticate
        let auth_success = match &self.config.auth {
            AuthMethod::Password(password) => {
                handle
                    .authenticate_password(&self.config.username, password)
                    .await
                    .map_err(|e| SshError::AuthFailed(e.to_string()))?
            }
            AuthMethod::PrivateKey { key_path, passphrase } => {
                let key = load_secret_key(key_path, passphrase.as_deref())
                    .map_err(|e| SshError::AuthFailed(format!("Failed to load key: {}", e)))?;
                handle
                    .authenticate_publickey(&self.config.username, Arc::new(key))
                    .await
                    .map_err(|e| SshError::AuthFailed(e.to_string()))?
            }
            AuthMethod::VaultRef(_) => {
                return Err(SshError::AuthFailed(
                    "Vault auth requires password resolution first".to_string(),
                ));
            }
        };

        if !auth_success {
            return Err(SshError::AuthFailed("Authentication rejected by server".to_string()));
        }

        // Open a session channel with PTY
        let channel = handle
            .channel_open_session()
            .await
            .map_err(|e| SshError::ChannelError(e.to_string()))?;

        self.handle = Some(handle);
        self.channel = Some(channel);
        self.is_connected = true;

        Ok(())
    }

    /// Request a PTY and start an interactive shell
    pub async fn request_shell(&mut self, cols: u32, rows: u32) -> Result<(), SshError> {
        let channel = self
            .channel
            .as_mut()
            .ok_or_else(|| SshError::ChannelError("No channel open".to_string()))?;

        channel
            .request_pty(false, "xterm-256color", cols, rows, 0, 0, &[])
            .await
            .map_err(|e: russh::Error| SshError::ChannelError(e.to_string()))?;

        channel
            .request_shell(false)
            .await
            .map_err(|e: russh::Error| SshError::ChannelError(e.to_string()))?;

        Ok(())
    }

    /// Send raw data (keyboard input) to the remote shell
    pub async fn send_data(&mut self, data: &[u8]) -> Result<(), SshError> {
        let channel = self
            .channel
            .as_mut()
            .ok_or_else(|| SshError::ChannelError("No channel open".to_string()))?;

        channel
            .data(data)
            .await
            .map_err(|e: russh::Error| SshError::ChannelError(e.to_string()))?;

        Ok(())
    }

    /// Send a command string (appends newline)
    pub async fn send_command(&mut self, command: &str) -> Result<(), SshError> {
        let data = format!("{}\n", command);
        self.send_data(data.as_bytes()).await
    }

    /// Resize the terminal window
    pub async fn resize(&mut self, cols: u32, rows: u32) -> Result<(), SshError> {
        let channel = self
            .channel
            .as_mut()
            .ok_or_else(|| SshError::ChannelError("No channel open".to_string()))?;

        channel
            .window_change(cols, rows, 0, 0)
            .await
            .map_err(|e: russh::Error| SshError::ChannelError(e.to_string()))?;

        Ok(())
    }

    /// Disconnect the session gracefully
    pub async fn disconnect(&mut self) -> Result<(), SshError> {
        if let Some(channel) = self.channel.take() {
            let mut c = channel;
            let _ = c.eof().await;
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle
                .disconnect(Disconnect::ByApplication, "User disconnect", "en")
                .await;
        }
        self.is_connected = false;
        Ok(())
    }
}

/// Global session manager that tracks all active SSH sessions
pub struct SessionManager {
    sessions: Arc<Mutex<std::collections::HashMap<Uuid, Arc<Mutex<SshSession>>>>>,
}

impl SessionManager {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(Mutex::new(std::collections::HashMap::new())),
        }
    }

    /// Create and connect a new SSH session
    pub async fn create_session(
        &self,
        config: SshConfig,
    ) -> Result<(Uuid, mpsc::UnboundedReceiver<Vec<u8>>), SshError> {
        let (output_tx, output_rx) = mpsc::unbounded_channel();
        let mut session = SshSession::new(config, output_tx);
        session.connect().await?;
        session.request_shell(80, 24).await?;

        let id = session.id;
        let session = Arc::new(Mutex::new(session));
        self.sessions.lock().await.insert(id, session);

        Ok((id, output_rx))
    }

    /// Get a session by ID
    pub async fn get_session(&self, id: &Uuid) -> Option<Arc<Mutex<SshSession>>> {
        self.sessions.lock().await.get(id).cloned()
    }

    /// Send data to a specific session
    pub async fn send_to_session(&self, id: &Uuid, data: &[u8]) -> Result<(), SshError> {
        let session = self
            .sessions
            .lock()
            .await
            .get(id)
            .cloned()
            .ok_or_else(|| SshError::SessionNotFound(id.to_string()))?;
        let mut guard = session.lock().await;
        guard.send_data(data).await
    }

    /// Disconnect and remove a session
    pub async fn close_session(&self, id: &Uuid) -> Result<(), SshError> {
        if let Some(session) = self.sessions.lock().await.remove(id) {
            let mut guard = session.lock().await;
            guard.disconnect().await?;
        }
        Ok(())
    }

    /// Get all active session IDs
    pub async fn list_sessions(&self) -> Vec<Uuid> {
        self.sessions.lock().await.keys().cloned().collect()
    }

    /// Resize a specific session's terminal
    pub async fn resize_session(
        &self,
        id: &Uuid,
        cols: u32,
        rows: u32,
    ) -> Result<(), SshError> {
        let session = self
            .sessions
            .lock()
            .await
            .get(id)
            .cloned()
            .ok_or_else(|| SshError::SessionNotFound(id.to_string()))?;
        let mut guard = session.lock().await;
        guard.resize(cols, rows).await
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}
