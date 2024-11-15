use reqwest::{Client, Response};
use url::Url;

use crate::{common::{error::Error, traits::client_trait_async::ClientTraitAsync}, error::payload::Payload};


#[derive(Debug)]
// Asynchronous client for the BugSnag error API.
pub struct ReqwestErrorAsync {
    pub url: Url,
    pub client: Client,
    pub (crate) payload: Payload
}

#[async_trait::async_trait]
impl ClientTraitAsync for ReqwestErrorAsync {
    type Response = Response;
    type Error = Error;

    async fn send(&mut self) -> Result<Self::Response, Self::Error> {
        Ok(
            self.client.post(self.url.clone())
                .json(&self.payload).send().await?
        )
    }
}

