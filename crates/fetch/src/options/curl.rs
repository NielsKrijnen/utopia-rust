/// Configuration options for the Curl adapter
pub(crate) struct Curl {
    /// Verify the peer's SSL certificate
    ssl_verify_peer: bool,
    /// Verify the host's SSL certificate
    ssl_verify_host: bool,
    /// Path to SSL certificate file
    ssl_certificate: Option<String>,
    /// Path to SSL private key file
    ssl_key: Option<String>,
    /// Path to CA bundle file
    ca_info: Option<String>,
    /// Path to directory containing CA certificates
    ca_path: Option<String>,
    /// Proxy URL (e.g., "http://proxy:8080")
    proxy: Option<String>,
    /// Proxy authentication (username:password)
    proxy_user_pwd: Option<String>,
    /// Proxy type
    proxy_type: curl::easy::ProxyType,
    /// HTTP version
    http_version: curl::easy::HttpVersion,
    /// Enable TCP keep-alive
    tcp_keep_alive: bool,
    /// TCP keep-alive idle time in seconds
    tcp_keep_idle: u32,
    /// TCP keep-alive interval in seconds
    tcp_keep_interval: u32,
    /// Buffer size for reading response
    buffer_size: u32,
    /// Enable verbose output for debugging
    verbose: bool,
}

impl std::fmt::Debug for Curl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Curl")
            .field("ssl_verify_peer", &self.ssl_verify_peer)
            .field("ssl_verify_host", &self.ssl_verify_host)
            .field("ssl_certificate", &self.ssl_certificate)
            .field("ssl_key", &self.ssl_key.as_ref().map(|_| "<redacted>"))
            .field("ca_info", &self.ca_info)
            .field("ca_path", &self.ca_path)
            .field("proxy", &self.proxy)
            .field(
                "proxy_user_pwd",
                &self.proxy_user_pwd.as_ref().map(|_| "<redacted>"),
            )
            .field("proxy_type", &self.proxy_type)
            .field("http_version", &self.http_version)
            .field("tcp_keep_alive", &self.tcp_keep_alive)
            .field("tcp_keep_idle", &self.tcp_keep_idle)
            .field("tcp_keep_interval", &self.tcp_keep_interval)
            .field("buffer_size", &self.buffer_size)
            .field("verbose", &self.verbose)
            .finish()
    }
}

impl Curl {
    pub fn new(
        ssl_verify_peer: Option<bool>,
        ssl_verify_host: Option<bool>,
        ssl_certificate: Option<String>,
        ssl_key: Option<String>,
        ca_info: Option<String>,
        ca_path: Option<String>,
        proxy: Option<String>,
        proxy_user_pwd: Option<String>,
        proxy_type: Option<curl::easy::ProxyType>,
        http_version: Option<curl::easy::HttpVersion>,
        tcp_keep_alive: Option<bool>,
        tcp_keep_idle: Option<u32>,
        tcp_keep_interval: Option<u32>,
        buffer_size: Option<u32>,
        verbose: Option<bool>,
    ) -> Self {
        Self {
            ssl_verify_peer: ssl_verify_peer.unwrap_or(true),
            ssl_verify_host: ssl_verify_host.unwrap_or(true),
            ssl_certificate,
            ssl_key,
            ca_info,
            ca_path,
            proxy,
            proxy_user_pwd,
            proxy_type: proxy_type.unwrap_or(curl::easy::ProxyType::Http),
            http_version: http_version.unwrap_or(curl::easy::HttpVersion::Any),
            tcp_keep_alive: tcp_keep_alive.unwrap_or(false),
            tcp_keep_idle: tcp_keep_idle.unwrap_or(60),
            tcp_keep_interval: tcp_keep_interval.unwrap_or(60),
            buffer_size: buffer_size.unwrap_or(16384),
            verbose: verbose.unwrap_or(false),
        }
    }

    pub fn ssl_verify_peer_val(&self) -> bool {
        self.ssl_verify_peer
    }

    pub fn ssl_verify_host_val(&self) -> bool {
        self.ssl_verify_host
    }

    pub fn ssl_certificate_val(&self) -> Option<&str> {
        self.ssl_certificate.as_deref()
    }

    pub fn ssl_key_val(&self) -> Option<&str> {
        self.ssl_key.as_deref()
    }

    pub fn ca_info_val(&self) -> Option<&str> {
        self.ca_info.as_deref()
    }

    pub fn ca_path_val(&self) -> Option<&str> {
        self.ca_path.as_deref()
    }

    pub fn proxy_val(&self) -> Option<&str> {
        self.proxy.as_deref()
    }

    pub fn proxy_user_pwd_val(&self) -> Option<&str> {
        self.proxy_user_pwd.as_deref()
    }

    pub fn proxy_type_val(&self) -> curl::easy::ProxyType {
        self.proxy_type
    }

    pub fn http_version_val(&self) -> curl::easy::HttpVersion {
        self.http_version
    }

    pub fn tcp_keep_alive_val(&self) -> bool {
        self.tcp_keep_alive
    }

    pub fn tcp_keep_idle_val(&self) -> u32 {
        self.tcp_keep_idle
    }

    pub fn tcp_keep_interval_val(&self) -> u32 {
        self.tcp_keep_interval
    }

    pub fn buffer_size_val(&self) -> u32 {
        self.buffer_size
    }

    pub fn verbose_val(&self) -> bool {
        self.verbose
    }
}
