use crate::error::AppError;
use lru::LruCache;
use std::num::NonZeroUsize;
use std::sync::Arc;
use tokio::sync::Mutex;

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

    pub async fn get_icon(&self, exe_path: &str) -> Result<Option<String>, AppError> {
        let cache_key = exe_path.to_string();

        {
            let mut cache = self.cache.lock().await;
            if let Some(data) = cache.get(&cache_key) {
                return Ok(Some(data.clone()));
            }
        }

        let data = Self::extract_icon(exe_path).await?;

        if let Some(ref d) = data {
            let mut cache = self.cache.lock().await;
            cache.put(cache_key, d.clone());
        }

        Ok(data)
    }

    async fn extract_icon(exe_path: &str) -> Result<Option<String>, AppError> {
        #[cfg(windows)]
        {
            Self::extract_windows_icon(exe_path)
        }
        #[cfg(target_os = "linux")]
        {
            Self::extract_linux_icon(exe_path)
        }
        #[cfg(not(any(windows, target_os = "linux")))]
        {
            Ok(None)
        }
    }

    /// Windows: placeholder real — infraestructura lista para SHGetFileInfoW.
    #[cfg(windows)]
    fn extract_windows_icon(_exe_path: &str) -> Result<Option<String>, AppError> {
        // TODO: Implementar con SHGetFileInfoW en hilo STA + CreateDIBSection + png encode.
        // Requiere manejo cuidadoso de tipos de windows-rs 0.58 (HWND, HDC, HBITMAP, etc.).
        Ok(Some(Self::generic_icon_svg("process")))
    }

    /// Linux: placeholder real — infraestructura lista para .desktop + freedesktop-icons.
    #[cfg(target_os = "linux")]
    fn extract_linux_icon(_exe_path: &str) -> Result<Option<String>, AppError> {
        // TODO: Implementar parseo de .desktop files y lookup en temas de iconos XDG.
        Ok(Some(Self::generic_icon_svg("process")))
    }

    /// Icono SVG genérico con la letra inicial del proceso
    pub fn generic_icon_svg(process_name: &str) -> String {
        let initial = process_name
            .chars()
            .next()
            .unwrap_or('?')
            .to_uppercase()
            .to_string();
        let color = Self::color_for_name(process_name);
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32">
            <rect width="32" height="32" rx="6" fill="{}"/>
            <text x="16" y="22" font-family="Arial, sans-serif" font-size="16" font-weight="bold" fill="white" text-anchor="middle">{}</text>
        </svg>"#,
            color, initial
        )
    }

    /// Color determinístico basado en el nombre del proceso
    fn color_for_name(name: &str) -> &'static str {
        let colors = [
            "#3b82f6", "#ef4444", "#10b981", "#f59e0b", "#8b5cf6",
            "#ec4899", "#06b6d4", "#84cc16", "#fb923c", "#a855f7",
        ];
        let mut hash = 0u32;
        for c in name.chars() {
            hash = hash.wrapping_mul(31).wrapping_add(c as u32);
        }
        colors[(hash as usize) % colors.len()]
    }

    pub fn cache_size(&self) -> usize {
        // Synchronous approximation: cache is protected by Mutex, but this is
        // called from sync contexts. Return 0 as placeholder.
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
    async fn icon_cache_miss_returns_svg() {
        let cache = IconCache::new();
        let result = cache.get_icon("/usr/bin/node").await.unwrap();
        assert!(result.is_some());
        let svg = result.unwrap();
        assert!(svg.contains("<svg"));
        assert!(svg.contains("text-anchor"));
    }

    #[test]
    fn generic_icon_svg_has_initial() {
        let svg = IconCache::generic_icon_svg("python");
        assert!(svg.contains("P"));
    }

    #[test]
    fn generic_icon_svg_has_color() {
        let svg = IconCache::generic_icon_svg("node");
        assert!(svg.contains("fill="));
    }

    #[test]
    fn color_is_deterministic() {
        let c1 = IconCache::color_for_name("node");
        let c2 = IconCache::color_for_name("node");
        assert_eq!(c1, c2);
    }

    #[test]
    fn cache_size_starts_at_zero() {
        let cache = IconCache::new();
        assert_eq!(cache.cache_size(), 0);
    }
}
