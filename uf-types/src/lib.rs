use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FuzzConfig {
    pub target_url: String,
    pub wordlist_path: String,
    pub concurrency: usize,
}
