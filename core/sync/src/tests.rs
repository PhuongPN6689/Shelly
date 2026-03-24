#[cfg(test)]
mod tests {
    use crate::conflict::{SyncMetadata, detect_conflict, ConflictResult};
    use chrono::Utc;

    #[test]
    fn test_conflict_detection() {
        let local = SyncMetadata {
            entity_id: "h1".to_string(),
            version: 10,
            content_hash: "hash_old".to_string(),
            last_modified: Utc::now(),
        };

        let remote = SyncMetadata {
            entity_id: "h1".to_string(),
            version: 11,
            content_hash: "hash_new".to_string(),
            last_modified: Utc::now(),
        };

        assert!(matches!(detect_conflict(&local, &remote), ConflictResult::RemoteAhead));

        let diverged_local = SyncMetadata {
            entity_id: "h1".to_string(),
            version: 11,
            content_hash: "hash_a".to_string(),
            last_modified: Utc::now(),
        };
        let diverged_remote = SyncMetadata {
            entity_id: "h1".to_string(),
            version: 11,
            content_hash: "hash_b".to_string(),
            last_modified: Utc::now(),
        };

        assert!(matches!(detect_conflict(&diverged_local, &diverged_remote), ConflictResult::Diverged));
    }

    #[test]
    fn test_local_ahead_detection() {
        let local = SyncMetadata {
            entity_id: "h1".to_string(),
            version: 15,
            content_hash: "hash_new".to_string(),
            last_modified: Utc::now(),
        };
        let remote = SyncMetadata {
            entity_id: "h1".to_string(),
            version: 10,
            content_hash: "hash_old".to_string(),
            last_modified: Utc::now(),
        };
        assert!(matches!(detect_conflict(&local, &remote), ConflictResult::LocalAhead));
    }

    #[test]
    fn test_identical_no_conflict() {
        let meta = SyncMetadata {
            entity_id: "h1".to_string(),
            version: 10,
            content_hash: "same".to_string(),
            last_modified: Utc::now(),
        };
        assert!(matches!(detect_conflict(&meta, &meta), ConflictResult::NoConflict));
    }
}
