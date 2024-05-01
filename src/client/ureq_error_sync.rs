use ureq::{Agent, Error as UreqError, Request, Response};
use url::Url;

use crate::event::error_payload::Payload;

use super::{ClientTrait, ClientTraitAsync};

#[derive(Debug)]
pub struct UreqErrorSync {
    pub url: Url,
    pub request: Request,
    pub payload: Payload
}

impl ClientTrait for UreqErrorSync {}

#[async_trait::async_trait]
impl ClientTraitAsync<Response, UreqError> for UreqErrorSync {
    async fn send(&mut self) -> Result<Response, UreqError> {
        todo!();
        // Ok(
        //   self.request.post(self.url.to_string().as_str())
        //     .send_json(&self.payload)?
        // )
    }
}