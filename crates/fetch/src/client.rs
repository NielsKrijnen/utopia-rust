use crate::adapter::Adapter;
use crate::options::curl::Curl;
use std::collections::HashMap;

const METHOD_GET: &str = "GET";
const METHOD_POST: &str = "POST";
const METHOD_PUT: &str = "PUT";
const METHOD_DELETE: &str = "DELETE";
const METHOD_HEAD: &str = "HEAD";
const METHOD_OPTIONS: &str = "OPTIONS";
const METHOD_CONNECT: &str = "CONNECT";
const METHOD_TRACE: &str = "TRACE";

const CONTENT_TYPE_APPLICATION_JSON: &str = "application/json";
const CONTENT_TYPE_APPLICATION_FORM_URLENCODED: &str = "application/x-www-form-urlencoded";
const CONTENT_TYPE_MULTIPART_FORM_DATA: &str = "multipart/form-data";
const CONTENT_TYPE_GRAPHQL: &str = "application/graphql";

struct Client<A: Adapter> {
    headers: HashMap<String, String>,
    timeout: u32,
    connect_timeout: u32,
    max_redirects: u8,
    allow_redirects: bool,
    user_agent: String,
    max_retries: u8,
    retry_delay: u32,

    retry_status_codes: Vec<u16>,
    json_encode_flags: Option<u8>,
    adapter: A,
}

impl<A: Adapter> Client<A> {
    pub fn new(adapter: Option<impl Adapter>) -> Self {
        Self {
            headers: HashMap::new(),
            timeout: 15000,
            connect_timeout: 5000,
            max_redirects: 5,
            allow_redirects: true,
            user_agent: "".into(),
            max_retries: 0,
            retry_delay: 1000,

            retry_status_codes: vec![500, 503],
            json_encode_flags: None,
            adapter: adapter.unwrap_or(Curl::new(
                None, None, None, None, None, None, None, None, None, None, None, None, None, None,
                None,
            )),
        }
    }
}
