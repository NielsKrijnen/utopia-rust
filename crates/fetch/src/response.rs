use crate::exception::Exception;
use serde_json::Value;
use serde_json::map::Map;
use std::collections::HashMap;

pub(crate) struct Response {
    /// Response Body
    body: Value,
    /// Response Headers
    headers: HashMap<String, String>,
    /// Response Status Code
    status_code: u16,
}

impl Response {
    pub fn new(status_code: u16, body: Value, headers: HashMap<String, String>) -> Self {
        Self {
            body,
            headers,
            status_code,
        }
    }

    pub fn get_body(&self) -> &Value {
        &self.body
    }

    pub fn get_headers(&self) -> &HashMap<String, String> {
        &self.headers
    }

    pub fn get_status_code(&self) -> u16 {
        self.status_code
    }

    pub fn text(&self) -> String {
        self.body.to_string()
    }

    pub fn json(&self) -> Result<&Map<String, Value>, Exception> {
        match self.body.as_object() {
            Some(body) => Ok(body),
            None => Err(Exception::new("Response body is not a valid JSON object")),
        }
    }

    pub fn blob(&self) -> String {
        self.body
            .to_string()
            .as_str()
            .bytes()
            .map(|b| format!("{:b}", b))
            .collect::<Vec<_>>()
            .join(" ")
    }
}
