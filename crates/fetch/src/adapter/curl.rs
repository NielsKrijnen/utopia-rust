use crate::adapter::Adapter;
use crate::response::Response;
use serde_json::Value;
use std::collections::HashMap;

struct Curl {}

impl Adapter for Curl {
    fn send<F: Fn()>(
        &self,
        url: String,
        method: String,
        body: Value,
        headers: HashMap<String, String>,
        options: crate::options::request::Request,
        chunk_callback: Option<F>,
    ) -> Response {
        Response::new(500, Value::Null, HashMap::new())
    }
}
