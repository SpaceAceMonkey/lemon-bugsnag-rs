use reqwest::{Client, Response};
use url::Url;
use crate::{event::error_payload::Payload, error::Error};
use super::client::{ClientTrait, ClientTraitAsync};


#[derive(Debug)]
pub struct ReqwestErrorAsync {
    pub url: Url,
    pub client: Client,
    pub payload: Payload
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

