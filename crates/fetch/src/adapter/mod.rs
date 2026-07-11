mod curl;

use crate::options::request::Request as RequestOptions;
use crate::response::Response;
use serde_json::Value;
use std::collections::HashMap;

/// Defines the contract for HTTP adapters
pub(crate) trait Adapter {
    fn send<F: Fn()>(
        &self,
        url: String,
        method: String,
        body: Value,
        headers: HashMap<String, String>,
        options: RequestOptions,
        chunk_callback: Option<F>,
    ) -> Response;
}
