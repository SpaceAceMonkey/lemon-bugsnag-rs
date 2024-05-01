use reqwest::blocking::Client;
use url::Url;
use crate::{error::Error, event::error_payload::Payload};
use super::client::{ClientTrait, ClientTraitSync};

/// Synchronous Reqwest client for the BugSnag error-reporting API.
pub struct ReqwestErrorSync {
    pub url: Url,
    pub client: Client,
    pub payload: Payload
}

impl ClientTrait for ReqwestErrorSync{}

impl ClientTraitSync<reqwest::blocking::Response, Error> for ReqwestErrorSync {
    fn send(&mut self) -> Result<reqwest::blocking::Response, Error> {
        Ok(self.client.post(self.url.clone()).json(&self.payload).send()?)
    }
}
