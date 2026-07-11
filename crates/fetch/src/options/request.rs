/// Configuration options for HTTP requests
pub(crate) struct Request {
    /// Request timeout in milliseconds
    timeout: u32,
    /// Connection timeout in milliseconds
    connect_timeout: u32,
    /// Maximum number of redirects to follow
    max_redirects: u8,
    /// Whether to follow redirects
    allow_redirects: bool,
    /// User agent string
    user_agent: String,
}

impl Request {
    pub fn new(
        timeout: Option<u32>,
        connect_timeout: Option<u32>,
        max_redirects: Option<u8>,
        allow_redirects: Option<bool>,
        user_agent: Option<String>,
    ) -> Self {
        Self {
            timeout: timeout.unwrap_or(15000),
            connect_timeout: connect_timeout.unwrap_or(5000),
            max_redirects: max_redirects.unwrap_or(5),
            allow_redirects: allow_redirects.unwrap_or(true),
            user_agent: user_agent.unwrap_or("".into()),
        }
    }

    pub fn timeout(&self) -> u32 {
        self.timeout
    }

    pub fn connect_timeout(&self) -> u32 {
        self.connect_timeout
    }

    pub fn max_redirects(&self) -> u8 {
        self.max_redirects
    }

    pub fn allow_redirects(&self) -> bool {
        self.allow_redirects
    }

    pub fn user_agent(&self) -> &str {
        &self.user_agent
    }
}
