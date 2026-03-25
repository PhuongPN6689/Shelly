// Shelly DB — SQLite Persistence Layer
// Provides CRUD operations for hosts, scripts, and command history.

pub mod hosts;
pub mod scripts;
pub mod history;
pub mod migrations;

pub use hosts::*;
pub use scripts::*;
pub use history::*;

use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DbError {
    #[error("Database error: {0}")]
    SqlxError(#[from] sqlx::Error),
    #[error("Migration error: {0}")]
    MigrationError(String),
    #[error("Not found: {0}")]
    NotFound(String),
}

/// Database connection pool wrapper
#[derive(Clone)]
pub struct Database {
    pub pool: SqlitePool,
}

impl Database {
    /// Create a new database connection and run migrations
    pub async fn new(database_url: &str) -> Result<Self, DbError> {
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect(database_url)
            .await?;

        let db = Self { pool };
        db.run_migrations().await?;
        Ok(db)
    }

    /// Create an in-memory database (for testing)
    pub async fn in_memory() -> Result<Self, DbError> {
        Self::new("sqlite::memory:").await
    }

    /// Run all database migrations
    async fn run_migrations(&self) -> Result<(), DbError> {
        sqlx::query(migrations::CREATE_HOSTS_TABLE)
            .execute(&self.pool)
            .await?;
        sqlx::query(migrations::CREATE_SCRIPTS_TABLE)
            .execute(&self.pool)
            .await?;
        sqlx::query(migrations::CREATE_HISTORY_TABLE)
            .execute(&self.pool)
            .await?;
        sqlx::query(migrations::CREATE_TUNNEL_CONFIGS_TABLE)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
