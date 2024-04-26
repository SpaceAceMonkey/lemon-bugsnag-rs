use ureq::{Agent, Response};
use url::Url;

use crate::{error::Error, event::error_payload::Payload};

use super::{ClientTrait, ClientTraitAsync};

#[derive(Debug)]
pub struct UreqErrorSync {
    pub url: Url,
    pub client: Agent,
    pub payload: Payload
}

impl ClientTrait for UreqErrorSync {}

#[async_trait::async_trait]
impl ClientTraitAsync<Response> for UreqErrorSync {
    async fn send(&mut self) -> Result<Response, Error> {
        Ok(
          self.client.post(self.url.to_string().as_str())
            .send_json(&self.payload)?
        )
    }
}