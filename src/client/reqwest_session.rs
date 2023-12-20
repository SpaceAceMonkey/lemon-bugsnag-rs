use std::collections::HashMap;
use reqwest::{Response, Error};
use super::{client::{ClientTrait, ClientType}};

#[derive(Debug)]
pub struct SessionClient {
    pub client_type: ClientType,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub endpoint: Option<String>,
    pub headers: HashMap<String, String>
}

impl SessionClient {
    pub fn new() -> SessionClient {
        SessionClient {
            client_type: ClientType::Session
            , host: Some("https://sessions.bugsnag.com/".into())
            , port: None
            , endpoint: None
            , headers: HashMap::new()
        }
    }
}

// impl ClientTrait<Response> for SessionClient{
//     fn send(&mut self) -> Result<Response, Error> {
//         todo!()
//     }
// }