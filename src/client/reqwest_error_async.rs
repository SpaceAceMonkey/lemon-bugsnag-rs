use reqwest::{Request, Client, Response};
use crate::{event::error_payload::Payload, error::Error};
use super::{client::{ClientTrait, ClientTraitAsync}};


// ToDo: Abstract into a struct that can be shared
// between the sync and async clients?
#[derive(Debug)]
pub struct ReqwestErrorAsync {
    pub url: String,
    pub client: Client,
    pub payload: Payload
}

impl ClientTrait for ReqwestErrorAsync{}

#[async_trait::async_trait]
impl ClientTraitAsync<Response> for ReqwestErrorAsync {
    async fn send(&mut self) -> Result<Response, Error> {
        Ok(self.client.post(&self.url).json(&self.payload).send().await?)
    }
}

