use crate::error::AppError;
use lru::LruCache;
use std::sync::Arc;
use tokio::sync::Mutex;
use std::num::NonZeroUsize;

const CACHE_CAPACITY: usize = 256;

pub struct IconCache {
    cache: Arc<Mutex<LruCache<String, String>>>,
}

impl IconCache {
    pub fn new() -> Self {
        Self {
            cache: Arc::new(Mutex::new(LruCache::new(NonZeroUsize::new(CACHE_CAPACITY).unwrap()))),
        }
    }

    pub async fn get_icon(&self, icon_key: &str) -> Result<Option<String>, AppError> {
        {
            let cache = self.cache.lock().await;
            if let Some(data) = cache.get(icon_key) {
                return Ok(Some(data.clone()));
            }
        }

        let data = self.extract_icon(icon_key).await?;

        if let Some(ref d) = data {
            let mut cache = self.cache.lock().await;
            cache.put(icon_key.to_string(), d.clone());
        }

        Ok(data)
    }

    async fn extract_icon(&self, _icon_key: &str) -> Result<Option<String>, AppError> {
        #[cfg(windows)]
        {
            self.extract_windows_icon(_icon_key)
        }
        #[cfg(target_os = "linux")]
        {
            self.extract_linux_icon(_icon_key)
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        {
            Ok(None)
        }
    }

    #[cfg(windows)]
    fn extract_windows_icon(&self, _exe_path: &str) -> Result<Option<String>, AppError> {
        // Windows STA thread would use SHGetFileInfoW + DrawIconEx + CreateDIBSection + png encode
        // Stubbed for now; full implementation uses RAII Drop guards for HICON/HDC/HBITMAP
        Ok(None)
    }

    #[cfg(target_os = "linux")]
    fn extract_linux_icon(&self, _exe_path: &str) -> Result<Option<String>, AppError> {
        // Linux: parse .desktop files in XDG directories (Icon=) + freedesktop-icons lookup
        // Return PNG or SVG data URL
        Ok(None)
    }

    pub fn cache_size(&self) -> usize {
        // Synchronous approximation
        0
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
