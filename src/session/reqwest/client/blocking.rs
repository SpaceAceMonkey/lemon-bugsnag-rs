use reqwest::blocking::Client;
use url::Url;

use crate::{common::{error::Error, traits::{client_trait::ClientTrait, client_trait_sync::ClientTraitSync}}, session::payload::Payload};

/// Synchronous Reqwest client for the BugSnag error-reporting API.
pub struct ReqwestSessionSync {
    pub url: Url,
    pub client: Client,
    pub payload: Payload
}

impl ClientTrait for ReqwestSessionSync{}

impl ClientTraitSync<reqwest::blocking::Response, Error> for ReqwestSessionSync {
    fn send(&mut self) -> Result<reqwest::blocking::Response, Error> {
        Ok(self.client.post(self.url.clone()).json(&self.payload).send()?)
    }
}
