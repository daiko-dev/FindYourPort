use crate::network::models::SocketEntry;

#[derive(Debug, Clone)]
pub struct SecurityAnalyzer {
    pub allowlisted_exes: Vec<String>,
}

impl SecurityAnalyzer {
    pub fn new() -> Self {
        Self {
            allowlisted_exes: Vec::new(),
        }
    }

    pub fn analyze(&self, _entry: &mut SocketEntry) {
        // Stub: heuristics not implemented yet
    }

    pub fn set_allowlist(&mut self, _exes: Vec<String>) {}
}

impl Default for SecurityAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyzer_new_works() {
        let _analyzer = SecurityAnalyzer::new();
    }
}
