// Script CRUD Operations
// Manage saved command scripts in SQLite database.

use crate::{Database, DbError};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Script {
    pub id: String,
    pub name: String,
    pub content: String,
    pub description: String,
    pub is_sensitive: bool,
    pub tags: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateScriptRequest {
    pub name: String,
    pub content: String,
    pub description: Option<String>,
    pub is_sensitive: Option<bool>,
    pub tags: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateScriptRequest {
    pub name: Option<String>,
    pub content: Option<String>,
    pub description: Option<String>,
    pub is_sensitive: Option<bool>,
    pub tags: Option<Vec<String>>,
}

impl Database {
    /// Create a new script entry
    pub async fn create_script(&self, req: CreateScriptRequest) -> Result<Script, DbError> {
        let id = Uuid::new_v4().to_string();
        let description = req.description.unwrap_or_default();
        let is_sensitive = req.is_sensitive.unwrap_or(false);
        let tags = serde_json::to_string(&req.tags.unwrap_or_default())
            .unwrap_or_else(|_| "[]".to_string());

        sqlx::query(
            "INSERT INTO scripts (id, name, content, description, is_sensitive, tags) VALUES (?, ?, ?, ?, ?, ?)"
        )
        .bind(&id)
        .bind(&req.name)
        .bind(&req.content)
        .bind(&description)
        .bind(is_sensitive)
        .bind(&tags)
        .execute(&self.pool)
        .await?;

        self.get_script(&id).await
    }

    /// Get a script by ID
    pub async fn get_script(&self, id: &str) -> Result<Script, DbError> {
        sqlx::query_as::<_, Script>("SELECT * FROM scripts WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or_else(|| DbError::NotFound(format!("Script {} not found", id)))
    }

    /// List all scripts
    pub async fn list_scripts(&self) -> Result<Vec<Script>, DbError> {
        Ok(
            sqlx::query_as::<_, Script>("SELECT * FROM scripts ORDER BY name")
                .fetch_all(&self.pool)
                .await?,
        )
    }

    /// Update a script
    pub async fn update_script(&self, id: &str, req: UpdateScriptRequest) -> Result<Script, DbError> {
        let current = self.get_script(id).await?;

        let name = req.name.unwrap_or(current.name);
        let content = req.content.unwrap_or(current.content);
        let description = req.description.unwrap_or(current.description);
        let is_sensitive = req.is_sensitive.unwrap_or(current.is_sensitive);
        let tags = req.tags
            .map(|t| serde_json::to_string(&t).unwrap_or_else(|_| "[]".to_string()))
            .unwrap_or(current.tags);

        sqlx::query(
            "UPDATE scripts SET name=?, content=?, description=?, is_sensitive=?, tags=?, updated_at=datetime('now') WHERE id=?"
        )
        .bind(&name)
        .bind(&content)
        .bind(&description)
        .bind(is_sensitive)
        .bind(&tags)
        .bind(id)
        .execute(&self.pool)
        .await?;

        self.get_script(id).await
    }

    /// Delete a script
    pub async fn delete_script(&self, id: &str) -> Result<(), DbError> {
        let result = sqlx::query("DELETE FROM scripts WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(DbError::NotFound(format!("Script {} not found", id)));
        }
        Ok(())
    }
}
