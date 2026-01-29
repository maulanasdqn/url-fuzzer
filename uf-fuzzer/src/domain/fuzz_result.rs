/// Result of fuzzing a single path on the target domain.
#[derive(Debug, Clone)]
pub struct FuzzResult {
    pub url: String,
    pub path: String,
    pub status_code: u16,
}

impl FuzzResult {
    pub fn new(url: String, path: String, status_code: u16) -> Self {
        Self {
            url,
            path,
            status_code,
        }
    }

    pub fn is_redirect(&self) -> bool {
        (300..400).contains(&self.status_code)
    }
}
