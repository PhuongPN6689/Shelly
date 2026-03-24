use serde::{Deserialize, Serialize};
use crate::conflict::SyncMetadata;
use reqwest::Client;

pub struct SyncClient {
    pub base_url: String,
    pub token: String,
    client: Client,
}

#[derive(Serialize, Deserialize)]
pub struct SyncPushRequest<T> {
    pub entity_type: String,
    pub data: T,
    pub metadata: SyncMetadata,
}

impl SyncClient {
    pub fn new(base_url: String, token: String) -> Self {
        Self {
            base_url,
            token,
            client: Client::new(),
        }
    }

    pub async fn push<T: Serialize>(&self, entity_type: &str, data: T, metadata: SyncMetadata) -> Result<(), String> {
        let url = format!("{}/v1/sync/push", self.base_url);
        let resp = self.client.post(url)
            .header("Authorization", format!("Bearer {}", self.token))
            .json(&SyncPushRequest {
                entity_type: entity_type.to_string(),
                data,
                metadata,
            })
            .send()
            .await
            .map_err(|e| e.to_string())?;

        if resp.status().is_success() {
            Ok(())
        } else {
            Err(format!("Push failed: {}", resp.status()))
        }
    }
}
