use std::collections::HashMap;

use super::{bs_client_type::BsClientType, bs_error_client::BsErrorClient};


pub struct BsClientBuilder {
    client_type: BsClientType,
    host: String,
    port: Option<String>,
    endpoint: String,
    headers: HashMap<String, String>
}

impl BsClientBuilder {
    pub fn error() -> BsErrorClient {
        todo!()
    }
}