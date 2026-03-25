// Host CRUD Operations
// Manage SSH host entries in the local SQLite database.

use crate::{Database, DbError};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Host {
    pub id: String,
    pub name: String,
    pub ip: String,
    pub port: i64,
    pub username: String,
    pub auth_type: String,
    pub password_encrypted: Option<String>,
    pub private_key_encrypted: Option<String>,
    pub vault_ref: Option<String>,
    pub tags: String,
    pub notes: String,
    pub last_connected_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateHostRequest {
    pub name: String,
    pub ip: String,
    pub port: Option<i64>,
    pub username: Option<String>,
    pub auth_type: String,
    pub password_encrypted: Option<String>,
    pub private_key_encrypted: Option<String>,
    pub vault_ref: Option<String>,
    pub tags: Option<Vec<String>>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateHostRequest {
    pub name: Option<String>,
    pub ip: Option<String>,
    pub port: Option<i64>,
    pub username: Option<String>,
    pub auth_type: Option<String>,
    pub password_encrypted: Option<String>,
    pub private_key_encrypted: Option<String>,
    pub vault_ref: Option<String>,
    pub tags: Option<Vec<String>>,
    pub notes: Option<String>,
}

impl Database {
    /// Create a new host entry
    pub async fn create_host(&self, req: CreateHostRequest) -> Result<Host, DbError> {
        let id = Uuid::new_v4().to_string();
        let port = req.port.unwrap_or(22);
        let username = req.username.unwrap_or_else(|| "root".to_string());
        let tags = serde_json::to_string(&req.tags.unwrap_or_default())
            .unwrap_or_else(|_| "[]".to_string());
        let notes = req.notes.unwrap_or_default();

        sqlx::query(
            r#"INSERT INTO hosts (id, name, ip, port, username, auth_type, password_encrypted, private_key_encrypted, vault_ref, tags, notes)
               VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"#
        )
        .bind(&id)
        .bind(&req.name)
        .bind(&req.ip)
        .bind(port)
        .bind(&username)
        .bind(&req.auth_type)
        .bind(&req.password_encrypted)
        .bind(&req.private_key_encrypted)
        .bind(&req.vault_ref)
        .bind(&tags)
        .bind(&notes)
        .execute(&self.pool)
        .await?;

        self.get_host(&id).await
    }

    /// Get a host by ID
    pub async fn get_host(&self, id: &str) -> Result<Host, DbError> {
        sqlx::query_as::<_, Host>("SELECT * FROM hosts WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or_else(|| DbError::NotFound(format!("Host {} not found", id)))
    }

    /// Get all hosts, optionally filtered by tag
    pub async fn list_hosts(&self, tag_filter: Option<&str>) -> Result<Vec<Host>, DbError> {
        if let Some(tag) = tag_filter {
            let pattern = format!("%\"{}%", tag);
            Ok(
                sqlx::query_as::<_, Host>("SELECT * FROM hosts WHERE tags LIKE ? ORDER BY name")
                    .bind(pattern)
                    .fetch_all(&self.pool)
                    .await?,
            )
        } else {
            Ok(
                sqlx::query_as::<_, Host>("SELECT * FROM hosts ORDER BY name")
                    .fetch_all(&self.pool)
                    .await?,
            )
        }
    }

    /// Update a host entry
    pub async fn update_host(&self, id: &str, req: UpdateHostRequest) -> Result<Host, DbError> {
        let current = self.get_host(id).await?;

        let name = req.name.unwrap_or(current.name);
        let ip = req.ip.unwrap_or(current.ip);
        let port = req.port.unwrap_or(current.port);
        let username = req.username.unwrap_or(current.username);
        let auth_type = req.auth_type.unwrap_or(current.auth_type);
        let password_encrypted = req.password_encrypted.or(current.password_encrypted);
        let private_key_encrypted = req.private_key_encrypted.or(current.private_key_encrypted);
        let vault_ref = req.vault_ref.or(current.vault_ref);
        let tags = req.tags
            .map(|t| serde_json::to_string(&t).unwrap_or_else(|_| "[]".to_string()))
            .unwrap_or(current.tags);
        let notes = req.notes.unwrap_or(current.notes);

        sqlx::query(
            r#"UPDATE hosts SET name=?, ip=?, port=?, username=?, auth_type=?, password_encrypted=?,
               private_key_encrypted=?, vault_ref=?, tags=?, notes=?, updated_at=datetime('now')
               WHERE id=?"#
        )
        .bind(&name)
        .bind(&ip)
        .bind(port)
        .bind(&username)
        .bind(&auth_type)
        .bind(&password_encrypted)
        .bind(&private_key_encrypted)
        .bind(&vault_ref)
        .bind(&tags)
        .bind(&notes)
        .bind(id)
        .execute(&self.pool)
        .await?;

        self.get_host(id).await
    }

    /// Delete a host by ID
    pub async fn delete_host(&self, id: &str) -> Result<(), DbError> {
        let result = sqlx::query("DELETE FROM hosts WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(DbError::NotFound(format!("Host {} not found", id)));
        }
        Ok(())
    }

    /// Update last connected timestamp
    pub async fn touch_host(&self, id: &str) -> Result<(), DbError> {
        sqlx::query("UPDATE hosts SET last_connected_at = datetime('now') WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    /// Search hosts by name or IP
    pub async fn search_hosts(&self, query: &str) -> Result<Vec<Host>, DbError> {
        let pattern = format!("%{}%", query);
        Ok(
            sqlx::query_as::<_, Host>(
                "SELECT * FROM hosts WHERE name LIKE ? OR ip LIKE ? ORDER BY name"
            )
            .bind(&pattern)
            .bind(&pattern)
            .fetch_all(&self.pool)
            .await?,
        )
    }
}
