use async_trait::async_trait;
use uf_errors::AppError;

use super::FuzzResult;

#[async_trait]
pub trait HttpClient: Send + Sync {
    async fn check_path(&self, base_url: &str, path: &str) -> Result<FuzzResult, AppError>;
}
