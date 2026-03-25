pub mod client;
pub mod git;
pub mod conflict;

use serde::{Deserialize, Serialize};
use shelly_db::hosts::Host;
use shelly_db::scripts::Script;
use shelly_db::history::CommandHistoryEntry;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct BackupData {
    pub hosts: Vec<Host>,
    pub scripts: Vec<Script>,
    pub history: Vec<CommandHistoryEntry>,
}

impl BackupData {
    pub fn to_json(&self) -> Result<String, String> {
        serde_json::to_string_pretty(self).map_err(|e| e.to_string())
    }

    pub fn from_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| e.to_string())
    }
}
