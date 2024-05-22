use ureq::{Error as UreqError, Request, Response};
use url::Url;

use crate::event::error_payload::Payload;

use super::{ClientTrait, ClientTraitSync};

#[derive(Debug)]
pub struct UreqErrorSync {
    pub url: Url,
    pub request: Request,
    pub payload: Payload
}

impl ClientTrait for UreqErrorSync {}

impl ClientTraitSync<Response, UreqError> for UreqErrorSync {
    fn send(&mut self) -> Result<Response, UreqError> {
        Ok(self.request.clone().send_json(self.payload.clone())?)
    }
}