use std::collections::HashMap;

use super::{bs_client_type::BsClientType, bs_client_trait::BsClientTrait};

#[derive(Debug)]
pub struct BsErrorClient {
    pub client_type: BsClientType,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub endpoint: Option<String>,
    pub headers: HashMap<String, String>
}

impl BsErrorClient {
    pub fn new() -> BsErrorClient {
        BsErrorClient {
            client_type: BsClientType::Error
            , host: Some("https://notify.bugsnag.com/".into())
            , port: None
            , endpoint: None
            , headers: HashMap::new()
        }
    }
}

impl BsClientTrait for BsErrorClient{
    fn send(&mut self) -> Result<(),()> {
        todo!()
    }
}

