use reqwest::blocking::Client;
use url::Url;

use crate::{common::{error::Error, traits::client_trait_sync::ClientTraitSync}, error::payload::Payload};

/// Synchronous Reqwest client for the BugSnag error-reporting API.
pub struct ReqwestErrorSync {
    pub url: Url,
    pub client: Client,
    pub (crate) payload: Payload
}

impl ClientTraitSync for ReqwestErrorSync {
    type Response = reqwest::blocking::Response;
    type Error = Error;

    fn send(&mut self) -> Result<Self::Response, Self::Error> {
        Ok(self.client.post(self.url.clone()).json(&self.payload).send()?)
    }
}
