use std::sync::Arc;

use futures::stream::{self, StreamExt};

use crate::domain::{FuzzResult, HttpClient};

pub struct FuzzPaths {
    http_client: Arc<dyn HttpClient>,
}

impl FuzzPaths {
    pub fn new(http_client: Arc<dyn HttpClient>) -> Self {
        Self { http_client }
    }

    pub async fn execute(
        &self,
        base_url: &str,
        paths: Vec<String>,
        concurrency: usize,
    ) -> Vec<FuzzResult> {
        let client = Arc::clone(&self.http_client);
        let base = base_url.to_string();

        stream::iter(paths)
            .map(|path| {
                let client = Arc::clone(&client);
                let base = base.clone();
                async move { client.check_path(&base, &path).await }
            })
            .buffer_unordered(concurrency)
            .filter_map(|result| async { result.ok() })
            .collect()
            .await
    }
}
