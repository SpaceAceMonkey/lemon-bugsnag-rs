use reqwest::blocking::Client;
use crate::{error::Error, event::error_payload::Payload};
use super::{client::{ClientTrait, ClientTraitSync}, builder::{BuilderOptions, BackendBuilderTrait}};
use reqwest::{ClientBuilder, blocking::ClientBuilder as ClientBuilderSync, header::{HeaderName, HeaderValue, HeaderMap}};
use crate::{event::{notifier::Notifier}};

/// Synchronous Reqwest client for the BugSnag error-reporting API.
pub struct ReqwestErrorSync {
    pub url: String,
    pub client: Client,
    // ToDo: Should the caller be able to modify the payload
    // or any other members of this struct?
    pub payload: Payload
}

impl ClientTrait for ReqwestErrorSync{}

impl ClientTraitSync<reqwest::blocking::Response> for ReqwestErrorSync {
    fn send(&mut self) -> Result<reqwest::blocking::Response, Error> {
        Ok(self.client.post(self.url.clone()).json(&self.payload).send()?)
    }
}
