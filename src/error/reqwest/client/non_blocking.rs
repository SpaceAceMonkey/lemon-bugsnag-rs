use reqwest::{Client, Response};
use url::Url;

use crate::{common::{error::Error, traits::{client_trait::ClientTrait, client_trait_async::ClientTraitAsync}}, error::payload::Payload};


#[derive(Debug)]
// Asynchronous client for the BugSnag error API.
pub struct ReqwestErrorAsync {
    pub url: Url,
    pub client: Client,
    pub (crate) payload: Payload
}

impl ClientTrait for ReqwestErrorAsync{}

#[async_trait::async_trait]
impl ClientTraitAsync<Response, Error> for ReqwestErrorAsync {
    async fn send(&mut self) -> Result<Response, Error> {
        Ok(
            self.client.post(self.url.clone())
                .json(&self.payload).send().await?
        )
    }
}

