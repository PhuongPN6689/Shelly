use std::time::Instant;
use crate::fields::{generate_sdk, encrypt_field};

#[test]
fn bench_encryption_latency() {
    let (sdk, _) = generate_sdk();
    let payload = vec![0u8; 4096]; // 4KB

    let start = Instant::now();
    for _ in 0..100 {
        let _ = encrypt_field(&payload, &sdk).unwrap();
    }
    let duration = start.elapsed() / 100;

    println!("Average encryption latency (4KB): {:?}", duration);
    assert!(duration.as_millis() < 50, "Encryption latency exceeds 50ms goal");
}
