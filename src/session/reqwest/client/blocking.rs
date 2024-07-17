use chrono::Timelike;
use reqwest::blocking::Client;
use url::Url;

use crate::{common::{error::Error, traits::{client_trait::ClientTrait, client_trait_sync::ClientTraitSync}}, session::payload::Payload};

/// Synchronous Reqwest client for the BugSnag error-reporting API.
/// TODO: to remove warning, we can add crate visibility to payload. Shouldn't be an
/// issue if payload is used to post to bugsnag
pub struct ReqwestSessionSync {
    pub url: Url,
    pub client: Client,
    pub (crate) payload: Payload
}

impl ClientTrait for ReqwestSessionSync{}

impl ClientTraitSync<reqwest::blocking::Response, Error> for ReqwestSessionSync {
    fn send(&mut self) -> Result<reqwest::blocking::Response, Error> {
        let mut time = chrono::Utc::now();
        time = time.with_second(0).unwrap_or(time);
        time = time.with_nanosecond(0).unwrap_or(time);

        let mut request_builder = self.client.post(self.url.clone());
        request_builder = request_builder.header("Bugsnag-Sent-At", time.to_rfc3339_opts(
            chrono::SecondsFormat::Millis,
            true
        ));

        Ok(request_builder.json(&self.payload).send()?)
    }
}
