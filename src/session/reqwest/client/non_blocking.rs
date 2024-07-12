use reqwest::{Client, Response};
use url::Url;

use crate::{common::{error::Error, traits::{client_trait::ClientTrait, client_trait_async::ClientTraitAsync}}, session::payload::Payload};


#[derive(Debug)]
pub struct ReqwestSessionAsync {
    pub url: Url,
    pub client: Client,
    pub (crate) payload: Payload
}

impl ReqwestSessionAsync {
    pub fn payload(&self) -> Payload {
        self.payload.clone()
    }
}

impl ClientTrait for ReqwestSessionAsync{}

#[async_trait::async_trait]
impl ClientTraitAsync<Response, Error> for ReqwestSessionAsync {
    async fn send(&mut self) -> Result<Response, Error> {
        Ok(
            self.client.post(self.url.clone())
                .json(&self.payload).send().await?
        )
    }
}

