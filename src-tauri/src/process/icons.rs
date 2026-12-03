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
