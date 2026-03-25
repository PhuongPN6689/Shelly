// SSH Session Manager
// Manages SSH connections using russh, handles authentication,
// channel creation, and data streaming to/from the terminal.

use russh::ChannelMsg;
use russh_keys::load_secret_key;
use std::sync::Arc;
use tokio::sync::{mpsc, Mutex};
use uuid::Uuid;
use thiserror::Error;
use serde::{Deserialize, Serialize};
use russh::Disconnect;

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

/// Commands sent from the session to the background channel task
#[derive(Debug)]
pub enum SshInput {
    Data(Vec<u8>),
    Resize { cols: u32, rows: u32 },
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
    handle: Option<Arc<russh::client::Handle<SshClientHandler>>>,
    /// Sender to forward keyboard input and control commands into the SSH channel
    input_tx: Option<mpsc::UnboundedSender<SshInput>>,
    sftp_channel: Option<crate::sftp::SftpManager>,
    tunnels: std::collections::HashMap<Uuid, crate::tunnel::ActiveTunnel>,
    /// Sender for outgoing data (SSH output → frontend)
    output_tx: mpsc::UnboundedSender<Vec<u8>>,
    /// Whether the session is currently active
    pub is_connected: bool,
}

/// Handler for SSH client events, forwards data to the session's output channel
#[derive(Clone)]
struct SshClientHandler {
    output_tx: mpsc::UnboundedSender<Vec<u8>>,
    shell_channel_id: Arc<Mutex<Option<russh::ChannelId>>>,
}

#[async_trait::async_trait]
impl russh::client::Handler for SshClientHandler {
    type Error = SshError;

    async fn check_server_key(
        &mut self,
        _server_public_key: &russh_keys::PublicKey,
    ) -> Result<bool, Self::Error> {
        // Accept all server keys (dev mode — add fingerprint verification for production)
        Ok(true)
    }

    async fn data(
        &mut self,
        channel: russh::ChannelId,
        data: &[u8],
        _session: &mut russh::client::Session,
    ) -> Result<(), Self::Error> {
        // Filter: only forward data if it belongs to our shell channel
        let shell_id = *self.shell_channel_id.lock().await;
        if Some(channel) == shell_id {
            // println!("📝 [SSH] Handler received shell data ({} bytes)", data.len());
            let _ = self.output_tx.send(data.to_vec());
        }
        Ok(())
    }

    async fn extended_data(
        &mut self,
        channel: russh::ChannelId,
        _ext: u32,
        data: &[u8],
        _session: &mut russh::client::Session,
    ) -> Result<(), Self::Error> {
        let shell_id = *self.shell_channel_id.lock().await;
        if Some(channel) == shell_id {
            // println!("📝 [SSH] Handler received extended shell data ({} bytes)", data.len());
            let _ = self.output_tx.send(data.to_vec());
        }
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
            input_tx: None,
            sftp_channel: None,
            tunnels: std::collections::HashMap::new(),
            output_tx,
            is_connected: false,
        }
    }

    /// Connect to the remote host, authenticate, open shell, and start reading output
    pub async fn connect(&mut self) -> Result<(), SshError> {
        let ssh_config = russh::client::Config::default();
        let shell_channel_id = Arc::new(Mutex::new(None));
        let handler = SshClientHandler {
            output_tx: self.output_tx.clone(),
            shell_channel_id: shell_channel_id.clone(),
        };

        println!("🐚 [SSH] Handshaking with {}:{}...", self.config.host, self.config.port);
        let mut handle = russh::client::connect(
            Arc::new(ssh_config),
            (self.config.host.as_str(), self.config.port),
            handler,
        )
        .await
        .map_err(|e| {
            println!("❌ [SSH] Handshake failed: {}", e);
            SshError::ConnectionFailed(e.to_string())
        })?;

        println!("🔑 [SSH] Authenticating as {}...", self.config.username);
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
            println!("❌ [SSH] Auth rejected for {}", self.config.username);
            return Err(SshError::AuthFailed("Authentication rejected by server".to_string()));
        }

        println!("✅ [SSH] Auth successful!");
        let handle = Arc::new(handle);

        println!("📺 [SSH] Opening session channel...");
        // Open a session channel
        let mut channel = handle
            .channel_open_session()
            .await
            .map_err(|e| {
                println!("❌ [SSH] Failed to open channel: {}", e);
                SshError::ChannelError(e.to_string())
            })?;
        
        // Mark this channel as the shell channel for the handler
        {
            let mut guard = shell_channel_id.lock().await;
            *guard = Some(channel.id());
            println!("🆔 [SSH] Shell channel identified: {:?}", channel.id());
        }

        println!("⌨️ [SSH] Requesting PTY...");
        // Request PTY (cols=220, rows=50 — will be resized by frontend)
        channel
            .request_pty(true, "xterm-256color", 220, 50, 0, 0, &[])
            .await
            .map_err(|e: russh::Error| {
                println!("❌ [SSH] PTY request failed: {}", e);
                SshError::ChannelError(e.to_string())
            })?;

        println!("🐚 [SSH] Requesting shell...");
        // Request interactive shell
        channel
            .request_shell(true)
            .await
            .map_err(|e: russh::Error| {
                println!("❌ [SSH] Shell request failed: {}", e);
                SshError::ChannelError(e.to_string())
            })?;

        println!("🚀 [SSH] Shell established, starting background task...");

        // ── Spawn background task to read channel output ──
        // This is the critical piece: channel.wait() yields ChannelMsg events
        // from the SSH server (data, exit status, etc.)
        let (input_tx, mut input_rx) = mpsc::unbounded_channel::<SshInput>();

        tokio::spawn(async move {
            loop {
                tokio::select! {
                    // Forward input and commands from frontend into SSH channel
                    Some(input) = input_rx.recv() => {
                        match input {
                            SshInput::Data(data) => {
                                if channel.data(data.as_ref()).await.is_err() {
                                    break;
                                }
                            }
                            SshInput::Resize { cols, rows } => {
                                let _ = channel.window_change(cols, rows, 0, 0).await;
                            }
                        }
                    }
                    // Receive output from SSH server
                    Some(msg) = channel.wait() => {
                        match msg {
                            // ChannelMsg::Data and ExtendedData are now handled 
                            // by SshClientHandler's data/extended_data methods.
                            // We only need to catch exit status and EOF here.
                            ChannelMsg::ExitStatus { exit_status } => {
                                println!("🔌 [SSH] Channel exit status: {}", exit_status);
                                break;
                            }
                            ChannelMsg::Eof => {
                                println!("🔌 [SSH] Channel EOF");
                                break;
                            }
                            _ => {}
                        }
                    }
                    else => break,
                }
            }
        });

        self.handle = Some(handle);
        self.input_tx = Some(input_tx);
        self.is_connected = true;

        Ok(())
    }

    /// (No-op — shell is now requested inside connect())
    pub async fn request_shell(&mut self, _cols: u32, _rows: u32) -> Result<(), SshError> {
        Ok(())
    }

    /// Send raw data (keyboard input) to the remote shell via input channel
    pub async fn send_data(&mut self, data: &[u8]) -> Result<(), SshError> {
        let tx = self
            .input_tx
            .as_ref()
            .ok_or_else(|| SshError::ChannelError("No active shell channel".to_string()))?;
        tx.send(SshInput::Data(data.to_vec()))
            .map_err(|_| SshError::ChannelError("SSH input channel closed".to_string()))?;
        Ok(())
    }

    /// Send a command string (appends newline)
    pub async fn send_command(&mut self, command: &str) -> Result<(), SshError> {
        let data = format!("{}\n", command);
        self.send_data(data.as_bytes()).await
    }

    /// Resize the terminal window — sends resize via handle's channel_window_change
    pub async fn resize(&mut self, cols: u32, rows: u32) -> Result<(), SshError> {
        let tx = self
            .input_tx
            .as_ref()
            .ok_or_else(|| SshError::ChannelError("No active shell channel".to_string()))?;
        
        tx.send(SshInput::Resize { cols, rows })
            .map_err(|_| SshError::ChannelError("SSH input channel closed".to_string()))?;
        
        tracing::debug!("Terminal resize request sent: {}x{}", cols, rows);
        Ok(())
    }

    /// Run SFTP list directory
    pub async fn sftp_list_dir(&mut self, path: &str) -> Result<Vec<crate::sftp::SftpFileItem>, SshError> {
        if self.sftp_channel.is_none() {
            let handle = self
                .handle
                .as_ref()
                .ok_or_else(|| SshError::ChannelError("No connection".to_string()))?
                .clone();
            let channel = handle
                .channel_open_session()
                .await
                .map_err(|e| SshError::ChannelError(e.to_string()))?;
            channel
                .request_subsystem(false, "sftp")
                .await
                .map_err(|e| SshError::ChannelError(e.to_string()))?;
            let manager = crate::sftp::SftpManager::new(channel)
                .await
                .map_err(|e| SshError::ChannelError(e))?;
            self.sftp_channel = Some(manager);
        }

        let sftp = self.sftp_channel.as_ref().unwrap();
        sftp.list_dir(path).await.map_err(|e| SshError::ChannelError(e))
    }

    /// Get the SFTP home directory (canonicalize "." to get user's home)
    pub async fn sftp_get_home(&mut self) -> Result<String, SshError> {
        if self.sftp_channel.is_none() {
            let handle = self
                .handle
                .as_ref()
                .ok_or_else(|| SshError::ChannelError("No connection".to_string()))?
                .clone();
            let channel = handle
                .channel_open_session()
                .await
                .map_err(|e| SshError::ChannelError(e.to_string()))?;
            channel
                .request_subsystem(false, "sftp")
                .await
                .map_err(|e| SshError::ChannelError(e.to_string()))?;
            let manager = crate::sftp::SftpManager::new(channel)
                .await
                .map_err(|e| SshError::ChannelError(e))?;
            self.sftp_channel = Some(manager);
        }

        let sftp = self.sftp_channel.as_ref().unwrap();
        sftp.get_home(&self.config.username).await.map_err(|e| SshError::ChannelError(e))
    }

    /// Start a port forwarding tunnel
    pub async fn start_tunnel(&mut self, config: crate::tunnel::TunnelConfig) -> Result<Uuid, SshError> {
        let handle = self
            .handle
            .as_ref()
            .ok_or_else(|| SshError::ChannelError("No connection".to_string()))?
            .clone();
        
        let tunnel_id = config.id;
        let active_tunnel = crate::tunnel::start_local_forward(handle, config).await?;
        self.tunnels.insert(tunnel_id, active_tunnel);
        Ok(tunnel_id)
    }

    /// Stop a port forwarding tunnel
    pub async fn stop_tunnel(&mut self, tunnel_id: &Uuid) -> Result<(), SshError> {
        if let Some(tunnel) = self.tunnels.remove(tunnel_id) {
            tunnel.stop();
            Ok(())
        } else {
            Err(SshError::ChannelError("Tunnel not found".to_string()))
        }
    }

    /// Disconnect the session gracefully
    pub async fn disconnect(&mut self) -> Result<(), SshError> {
        self.sftp_channel = None;
        for (_, tunnel) in self.tunnels.drain() {
            tunnel.stop();
        }
        // Drop input_tx — causes the background channel loop to exit
        self.input_tx = None;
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
        let session = SshSession::new(config, output_tx);
        let id = session.id;
        let session_arc = Arc::new(Mutex::new(session));

        // 1. Insert into map immediately to release the global lock
        // and make the session visible to other commands.
        self.sessions.lock().await.insert(id, session_arc.clone());

        // 2. Perform connection outside the global lock
        let mut guard = session_arc.lock().await;
        if let Err(e) = guard.connect().await {
            // Cleanup on failure
            self.sessions.lock().await.remove(&id);
            return Err(e);
        }

        // Request shell
        if let Err(e) = guard.request_shell(80, 24).await {
            self.sessions.lock().await.remove(&id);
            return Err(e);
        }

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

    /// List directory using SFTP
    pub async fn sftp_list_dir(&self, id: &Uuid, path: &str) -> Result<Vec<crate::sftp::SftpFileItem>, SshError> {
        let session = self
            .sessions
            .lock()
            .await
            .get(id)
            .cloned()
            .ok_or_else(|| SshError::SessionNotFound(id.to_string()))?;
        let mut guard = session.lock().await;
        guard.sftp_list_dir(path).await
    }

    /// Get the SFTP home directory (the user's default working directory)
    pub async fn sftp_get_home(&self, id: &Uuid) -> Result<String, SshError> {
        let session = self
            .sessions
            .lock()
            .await
            .get(id)
            .cloned()
            .ok_or_else(|| SshError::SessionNotFound(id.to_string()))?;
        let mut guard = session.lock().await;
        guard.sftp_get_home().await
    }

    /// Start a tunnel for a specific session
    pub async fn start_session_tunnel(&self, id: &Uuid, config: crate::tunnel::TunnelConfig) -> Result<Uuid, SshError> {
        let session = self
            .sessions
            .lock()
            .await
            .get(id)
            .cloned()
            .ok_or_else(|| SshError::SessionNotFound(id.to_string()))?;
        let mut guard = session.lock().await;
        guard.start_tunnel(config).await
    }

    /// Stop a tunnel for a specific session
    pub async fn stop_session_tunnel(&self, id: &Uuid, tunnel_id: &Uuid) -> Result<(), SshError> {
        let session = self
            .sessions
            .lock()
            .await
            .get(id)
            .cloned()
            .ok_or_else(|| SshError::SessionNotFound(id.to_string()))?;
        let mut guard = session.lock().await;
        guard.stop_tunnel(tunnel_id).await
    }

    /// Broadcast raw data to multiple sessions
    pub async fn broadcast_data(&self, session_ids: Vec<Uuid>, data: &[u8]) -> crate::multiplexer::BroadcastResult {
        let multiplexer = crate::multiplexer::CommandMultiplexer::new(self);
        multiplexer.broadcast_data(data, crate::multiplexer::BroadcastTarget::Selected(session_ids)).await
    }

    /// Broadcast resize to multiple sessions
    pub async fn broadcast_resize(&self, session_ids: Vec<Uuid>, cols: u32, rows: u32) -> crate::multiplexer::BroadcastResult {
        let multiplexer = crate::multiplexer::CommandMultiplexer::new(self);
        multiplexer.broadcast_resize(cols, rows, crate::multiplexer::BroadcastTarget::Selected(session_ids)).await
    }
}

impl Default for SessionManager {
    fn default() -> Self {
        Self::new()
    }
}
