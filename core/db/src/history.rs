// Command History Operations
// Track executed commands per host/session.

use crate::{Database, DbError};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CommandHistoryEntry {
    pub id: String,
    pub host_id: Option<String>,
    pub session_id: Option<String>,
    pub command: String,
    pub executed_at: String,
}

impl Database {
    /// Record a command in history
    pub async fn add_history(
        &self,
        host_id: Option<&str>,
        session_id: Option<&str>,
        command: &str,
    ) -> Result<CommandHistoryEntry, DbError> {
        let id = Uuid::new_v4().to_string();

        sqlx::query(
            "INSERT INTO command_history (id, host_id, session_id, command) VALUES (?, ?, ?, ?)"
        )
        .bind(&id)
        .bind(host_id)
        .bind(session_id)
        .bind(command)
        .execute(&self.pool)
        .await?;

        sqlx::query_as::<_, CommandHistoryEntry>(
            "SELECT * FROM command_history WHERE id = ?"
        )
        .bind(&id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| e.into())
    }

    /// Get command history for a specific host (most recent first)
    pub async fn get_host_history(
        &self,
        host_id: &str,
        limit: i64,
    ) -> Result<Vec<CommandHistoryEntry>, DbError> {
        Ok(
            sqlx::query_as::<_, CommandHistoryEntry>(
                "SELECT * FROM command_history WHERE host_id = ? ORDER BY executed_at DESC LIMIT ?"
            )
            .bind(host_id)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?,
        )
    }

    /// Get global command history (most recent first)
    pub async fn get_global_history(
        &self,
        limit: i64,
    ) -> Result<Vec<CommandHistoryEntry>, DbError> {
        Ok(
            sqlx::query_as::<_, CommandHistoryEntry>(
                "SELECT * FROM command_history ORDER BY executed_at DESC LIMIT ?"
            )
            .bind(limit)
            .fetch_all(&self.pool)
            .await?,
        )
    }

    /// Search command history
    pub async fn search_history(
        &self,
        query: &str,
        limit: i64,
    ) -> Result<Vec<CommandHistoryEntry>, DbError> {
        let pattern = format!("%{}%", query);
        Ok(
            sqlx::query_as::<_, CommandHistoryEntry>(
                "SELECT * FROM command_history WHERE command LIKE ? ORDER BY executed_at DESC LIMIT ?"
            )
            .bind(&pattern)
            .bind(limit)
            .fetch_all(&self.pool)
            .await?,
        )
    }

    /// Clear all history for a host
    pub async fn clear_host_history(&self, host_id: &str) -> Result<u64, DbError> {
        let result = sqlx::query("DELETE FROM command_history WHERE host_id = ?")
            .bind(host_id)
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }

    /// Clear all history
    pub async fn clear_all_history(&self) -> Result<u64, DbError> {
        let result = sqlx::query("DELETE FROM command_history")
            .execute(&self.pool)
            .await?;
        Ok(result.rows_affected())
    }
}
