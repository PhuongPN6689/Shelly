// SQL Migration Definitions
// All schema DDL statements for SQLite database.

pub const CREATE_HOSTS_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS hosts (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    ip TEXT NOT NULL,
    port INTEGER NOT NULL DEFAULT 22,
    username TEXT NOT NULL DEFAULT 'root',
    auth_type TEXT NOT NULL DEFAULT 'password',
    password_encrypted TEXT,
    private_key_encrypted TEXT,
    vault_ref TEXT,
    tags TEXT DEFAULT '[]',
    notes TEXT DEFAULT '',
    last_connected_at TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

pub const CREATE_SCRIPTS_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS scripts (
    id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    content TEXT NOT NULL,
    description TEXT DEFAULT '',
    is_sensitive INTEGER NOT NULL DEFAULT 0,
    tags TEXT DEFAULT '[]',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

pub const CREATE_HISTORY_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS command_history (
    id TEXT PRIMARY KEY NOT NULL,
    host_id TEXT,
    session_id TEXT,
    command TEXT NOT NULL,
    executed_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY(host_id) REFERENCES hosts(id) ON DELETE SET NULL
);
"#;

pub const CREATE_TUNNEL_CONFIGS_TABLE: &str = r#"
CREATE TABLE IF NOT EXISTS tunnel_configs (
    id TEXT PRIMARY KEY NOT NULL,
    host_id TEXT NOT NULL,
    direction TEXT NOT NULL DEFAULT 'local',
    local_host TEXT NOT NULL DEFAULT '127.0.0.1',
    local_port INTEGER NOT NULL,
    remote_host TEXT NOT NULL DEFAULT '127.0.0.1',
    remote_port INTEGER NOT NULL,
    auto_start INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    FOREIGN KEY(host_id) REFERENCES hosts(id) ON DELETE CASCADE
);
"#;
