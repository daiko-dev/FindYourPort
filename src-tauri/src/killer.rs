use crate::error::AppError;

pub struct ProcessKiller;

impl ProcessKiller {
    pub fn new() -> Self {
        Self
    }

    pub async fn kill(
        &self,
        _pid: u32,
        _expected_start_time: Option<u64>,
        _force: bool,
        _elevated: bool,
    ) -> Result<(), AppError> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn killer_new_works() {
        let _killer = ProcessKiller::new();
    }
}
