use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
pub struct SyncMetadata {
    pub entity_id: String,
    pub version: i32,
    pub content_hash: String,
    pub last_modified: DateTime<Utc>,
}

pub enum ConflictResult {
    NoConflict,
    LocalAhead,
    RemoteAhead,
    Diverged, // Both changed, hashes differ
}

pub fn detect_conflict(local: &SyncMetadata, remote: &SyncMetadata) -> ConflictResult {
    if local.content_hash == remote.content_hash {
        return ConflictResult::NoConflict;
    }

    if local.version > remote.version {
        ConflictResult::LocalAhead
    } else if remote.version > local.version {
        ConflictResult::RemoteAhead
    } else {
        ConflictResult::Diverged
    }
}
