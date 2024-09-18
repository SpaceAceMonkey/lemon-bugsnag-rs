use ureq::{Error as UreqError, Request, Response};
use url::Url;

use crate::{common::traits::{client_trait::ClientTrait, client_trait_sync::ClientTraitSync}, error::payload::Payload};

#[derive(Debug)]
// Synchronous Ureq client for the BugSnag error reporting API.
pub struct UreqErrorSync {
    pub url: Url,
    pub request: Request,
    pub (crate) payload: Payload
}

impl ClientTrait for UreqErrorSync {}

impl ClientTraitSync<Response, UreqError> for UreqErrorSync {
    fn send(&mut self) -> Result<Response, UreqError> {
        Ok(self.request.clone().send_json(self.payload.clone())?)
    }
}