use std::collections::HashMap;

use reqwest::{Response, Error};

use crate::bs_error::bs_error::BsError;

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

// impl BsClientTrait<Response> for BsSessionClient{
//     fn send(&mut self) -> Result<Response, BsError> {
//         todo!()
//     }
// }