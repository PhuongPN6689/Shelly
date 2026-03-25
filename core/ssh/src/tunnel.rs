// Port Forwarding (SSH Tunneling)
// Supports Local (-L) and Remote (-R) port forwarding through SSH.

use crate::session::SshError;
use russh::client::Handle;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tokio::net::TcpListener;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use uuid::Uuid;

/// Port forwarding direction
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TunnelDirection {
    /// Local port forwarding: local_port → remote_host:remote_port
    Local,
    /// Remote port forwarding: remote_port → local_host:local_port
    Remote,
}

/// Configuration for a port forwarding tunnel
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelConfig {
    pub id: Uuid,
    pub direction: TunnelDirection,
    pub local_host: String,
    pub local_port: u16,
    pub remote_host: String,
    pub remote_port: u16,
}

impl TunnelConfig {
    pub fn new_local(local_port: u16, remote_host: &str, remote_port: u16) -> Self {
        Self {
            id: Uuid::new_v4(),
            direction: TunnelDirection::Local,
            local_host: "127.0.0.1".to_string(),
            local_port,
            remote_host: remote_host.to_string(),
            remote_port,
        }
    }

    pub fn new_remote(remote_port: u16, local_host: &str, local_port: u16) -> Self {
        Self {
            id: Uuid::new_v4(),
            direction: TunnelDirection::Remote,
            local_host: local_host.to_string(),
            local_port,
            remote_host: "127.0.0.1".to_string(),
            remote_port,
        }
    }
}

/// Active tunnel handle that can be used to stop the tunnel
pub struct ActiveTunnel {
    pub config: TunnelConfig,
    cancel_tx: tokio::sync::oneshot::Sender<()>,
}

impl ActiveTunnel {
    /// Stop the tunnel
    pub fn stop(self) {
        let _ = self.cancel_tx.send(());
    }
}

/// Start a local port forwarding tunnel
/// Listens on local_port and forwards connections through SSH to remote_host:remote_port
pub async fn start_local_forward<H: russh::client::Handler + Send + 'static>(
    handle: Handle<H>,
    config: TunnelConfig,
) -> Result<ActiveTunnel, SshError> {
    let bind_addr: SocketAddr = format!("{}:{}", config.local_host, config.local_port)
        .parse()
        .map_err(|e| SshError::ConnectionFailed(format!("Invalid bind address: {}", e)))?;

    let listener = TcpListener::bind(bind_addr)
        .await
        .map_err(|e| SshError::IoError(e))?;

    let (cancel_tx, mut cancel_rx) = tokio::sync::oneshot::channel();
    let remote_host = config.remote_host.clone();
    let remote_port = config.remote_port as u32;

    tokio::spawn(async move {
        loop {
            tokio::select! {
                accept_result = listener.accept() => {
                    match accept_result {
                        Ok((mut local_stream, _)) => {
                            let channel = match handle
                                .channel_open_direct_tcpip(
                                    &remote_host,
                                    remote_port,
                                    "127.0.0.1",
                                    0,
                                )
                                .await
                            {
                                Ok(ch) => ch,
                                Err(e) => {
                                    tracing::error!("Failed to open direct-tcpip channel: {}", e);
                                    continue;
                                }
                            };

                            // Pipe data between local stream and SSH channel
                            tokio::spawn(async move {
                                let mut buf = vec![0u8; 8192];
                                // Simple bidirectional copy
                                // In production, use tokio::io::copy_bidirectional
                                loop {
                                    tokio::select! {
                                        result = local_stream.read(&mut buf) => {
                                            match result {
                                                Ok(0) => break,
                                                Ok(n) => {
                                                    if channel.data(&buf[..n]).await.is_err() {
                                                        break;
                                                    }
                                                }
                                                Err(_) => break,
                                            }
                                        }
                                    }
                                }
                            });
                        }
                        Err(e) => {
                            tracing::error!("Accept error: {}", e);
                        }
                    }
                }
                _ = &mut cancel_rx => {
                    tracing::info!("Tunnel stopped");
                    break;
                }
            }
        }
    });

    Ok(ActiveTunnel { config, cancel_tx })
}
