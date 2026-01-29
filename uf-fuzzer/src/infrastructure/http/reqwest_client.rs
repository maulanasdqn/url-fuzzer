use async_trait::async_trait;
use reqwest::Client;
use uf_errors::AppError;

use crate::domain::{FuzzResult, HttpClient};

pub struct ReqwestHttpClient {
    client: Client,
}

impl ReqwestHttpClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(std::time::Duration::from_secs(10))
            .build()
            .expect("failed to build HTTP client");

        Self { client }
    }
}

#[async_trait]
impl HttpClient for ReqwestHttpClient {
    async fn check_path(&self, base_url: &str, path: &str) -> Result<FuzzResult, AppError> {
        let url = format!("{}/{}", base_url.trim_end_matches('/'), path.trim_start_matches('/'));

        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| AppError::HttpError(e.to_string()))?;

        let status_code = response.status().as_u16();

        Ok(FuzzResult::new(url, path.to_string(), status_code))
    }
}
