use std::fmt;

#[derive(Debug)]
pub(crate) struct Exception {
    message: String,
}

impl fmt::Display for Exception {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Exception: {}", self.message)
    }
}

impl std::error::Error for Exception {}

impl Exception {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}
