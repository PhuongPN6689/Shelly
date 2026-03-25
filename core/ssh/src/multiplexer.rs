// Command Multiplexer
// Broadcasts commands to multiple SSH sessions simultaneously.
// Supports selective broadcasting (broadcast to tagged/selected sessions only).

use crate::session::{SessionManager, SshError};
use uuid::Uuid;
use serde::{Deserialize, Serialize};

/// Broadcast mode configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum BroadcastTarget {
    /// Send to all active sessions
    All,
    /// Send to specific sessions by ID
    Selected(Vec<Uuid>),
}

/// Result of a broadcast operation
#[derive(Debug, Serialize)]
pub struct BroadcastResult {
    pub total: usize,
    pub success: usize,
    pub failures: Vec<BroadcastFailure>,
}

#[derive(Debug, Serialize)]
pub struct BroadcastFailure {
    pub session_id: Uuid,
    pub error: String,
}

/// Multiplexer that broadcasts commands to multiple sessions
pub struct CommandMultiplexer<'a> {
    manager: &'a SessionManager,
}

impl<'a> CommandMultiplexer<'a> {
    pub fn new(manager: &'a SessionManager) -> Self {
        Self { manager }
    }

    /// Broadcast a command string to multiple sessions
    pub async fn broadcast_command(
        &self,
        command: &str,
        target: BroadcastTarget,
    ) -> BroadcastResult {
        let data = format!("{}\n", command);
        self.broadcast_data(data.as_bytes(), target).await
    }

    /// Broadcast raw data to multiple sessions
    pub async fn broadcast_data(
        &self,
        data: &[u8],
        target: BroadcastTarget,
    ) -> BroadcastResult {
        let session_ids = match target {
            BroadcastTarget::All => self.manager.list_sessions().await,
            BroadcastTarget::Selected(ids) => ids,
        };

        let total = session_ids.len();
        let mut success = 0;
        let mut failures = Vec::new();

        for session_id in &session_ids {
            match self.manager.send_to_session(session_id, data).await {
                Ok(()) => success += 1,
                Err(e) => failures.push(BroadcastFailure {
                    session_id: *session_id,
                    error: e.to_string(),
                }),
            }
        }

        BroadcastResult {
            total,
            success,
            failures,
        }
    }

    /// Resize all targeted sessions simultaneously
    pub async fn broadcast_resize(
        &self,
        cols: u32,
        rows: u32,
        target: BroadcastTarget,
    ) -> BroadcastResult {
        let session_ids = match target {
            BroadcastTarget::All => self.manager.list_sessions().await,
            BroadcastTarget::Selected(ids) => ids,
        };

        let total = session_ids.len();
        let mut success = 0;
        let mut failures = Vec::new();

        for session_id in &session_ids {
            match self.manager.resize_session(session_id, cols, rows).await {
                Ok(()) => success += 1,
                Err(e) => failures.push(BroadcastFailure {
                    session_id: *session_id,
                    error: e.to_string(),
                }),
            }
        }

        BroadcastResult {
            total,
            success,
            failures,
        }
    }
}
