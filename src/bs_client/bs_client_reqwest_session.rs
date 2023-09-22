use std::collections::HashMap;

use super::{bs_client_type::BsClientType, bs_client_trait::BsClientTrait};

#[derive(Debug)]
pub struct BsSessionClient {
    pub client_type: BsClientType,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub endpoint: Option<String>,
    pub headers: HashMap<String, String>
}

impl BsSessionClient {
    pub fn new() -> BsSessionClient {
        BsSessionClient {
            client_type: BsClientType::Session
            , host: Some("https://sessions.bugsnag.com/".into())
            , port: None
            , endpoint: None
            , headers: HashMap::new()
        }
    }
}

impl BsClientTrait for BsSessionClient{
    fn send(&mut self) -> Result<(),()> {
        todo!()
    }
}