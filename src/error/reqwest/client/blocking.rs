use reqwest::blocking::Client;
use url::Url;

use crate::{common::{error::Error, traits::{client_trait::ClientTrait, client_trait_sync::ClientTraitSync}}, error::payload::Payload};

/// Synchronous Reqwest client for the BugSnag error-reporting API.
pub struct ReqwestErrorSync {
    pub url: Url,
    pub client: Client,
    pub (crate) payload: Payload
}

impl ClientTrait for ReqwestErrorSync{}

impl ClientTraitSync<reqwest::blocking::Response, Error> for ReqwestErrorSync {
    fn send(&mut self) -> Result<reqwest::blocking::Response, Error> {
        Ok(self.client.post(self.url.clone()).json(&self.payload).send()?)
    }
}
