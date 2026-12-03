use crate::error::AppError;

pub struct IconCache;

impl IconCache {
    pub fn new() -> Self {
        Self
    }

    pub async fn get_icon(&self, _icon_key: &str) -> Result<Option<String>, AppError> {
        Ok(None)
    }
}

impl Default for IconCache {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn icon_cache_miss_returns_none() {
        let cache = IconCache::new();
        let result = cache.get_icon("nonexistent_key").await.unwrap();
        assert_eq!(result, None);
    }
}
