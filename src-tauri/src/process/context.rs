pub struct ProcessContext;

impl ProcessContext {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ProcessContext {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn context_new_works() {
        let _ctx = ProcessContext::new();
    }
}
