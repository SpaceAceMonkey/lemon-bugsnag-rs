use chrono::Timelike;
use ureq::{Error as UreqError, Request, Response};
use url::Url;

use crate::{
    common::traits::{
        client_trait::ClientTrait, client_trait_sync::ClientTraitSync
    }, session::payload::Payload
};

#[derive(Debug)]
// Synchronous Ureq client for the BugSnag error reporting API.
pub struct UreqSessionSync {
    pub url: Url,
    pub request: Request,
    pub (crate) payload: Payload
}

impl ClientTrait for UreqSessionSync {}

impl ClientTraitSync<Response, UreqError> for UreqSessionSync {
    fn send(&mut self) -> Result<Response, UreqError> {
        let mut time = chrono::Utc::now();
        time = time.with_second(0).unwrap_or(time);
        time = time.with_nanosecond(0).unwrap_or(time);
        let request = self.request.clone().set("Bugsnag-Sent-At", &time.to_string());

        Ok(request.send_json(self.payload.clone())?)
    }
}