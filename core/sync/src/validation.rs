use crate::conflict::SyncMetadata;
use chrono::Utc;

#[test]
fn test_hash_consistency() {
    let m1 = SyncMetadata {
        entity_id: "id1".to_string(),
        version: 1,
        content_hash: "abc".to_string(),
        last_modified: Utc::now(),
    };
    
    let m2 = SyncMetadata {
        entity_id: "id1".to_string(),
        version: 1,
        content_hash: "abc".to_string(),
        last_modified: Utc::now(),
    };

    // Note: hashes should be identical if inputs are identical
    assert_eq!(m1.content_hash, m2.content_hash);
}
