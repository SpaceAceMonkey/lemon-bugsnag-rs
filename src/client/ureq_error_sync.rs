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
        // TODO: This is shown to be working, but I don't understand why. Without clone(),
        // I'm getting an error mentioning self.request is being moved. 
        // Why does this matter though? Is it because I'm passing a mutable reference to the 
        // function. This doesn't make sense as self is still a reference at this point. We
        // should be able to make any changes we want.
        Ok(self.request.clone().call()?)
    }
}