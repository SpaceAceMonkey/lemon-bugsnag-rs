use reqwest::blocking::Client;

use crate::{bs_event::bs_payload_error::BsPayloadError, bs_error::bs_error::BsError};

use super::bs_client_trait::{BsClientTrait, BsClientTraitSync};

pub struct BsClientReqwestErrorSync {
    pub url: String,
    pub client: Client,
    // ToDo: Should the caller be able to modify the payload
    // or any other members of this struct?
    pub payload: BsPayloadError
}

impl BsClientTrait for BsClientReqwestErrorSync{}

impl BsClientTraitSync<reqwest::blocking::Response> for BsClientReqwestErrorSync {
    fn send(&mut self) -> Result<reqwest::blocking::Response, BsError> {
        Ok(self.client.post(self.url.clone()).json(&self.payload).send()?)
    }
}