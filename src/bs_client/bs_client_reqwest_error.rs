use reqwest::{Request, Client, Response, Error};

use crate::{bs_builder::bs_backend_builder_trait::BsBackendBuilderTrait, bs_event::bs_payload_error::BsPayloadError, bs_error::bs_error::BsError};
use super::{bs_client_trait::{BsClientTrait, BsClientTraitAsync}, bs_client_type::BsClientType};


// ToDo: Abstract into a struct that can be shared
// between the sync and async clients?
pub struct BsClientReqwestError {
    pub url: String,
    pub client: Client,
    pub payload: BsPayloadError
}

impl BsClientReqwestError {
    pub async fn send_async(&mut self) -> Result<Response, BsError> {
        Ok(self.client.post(&self.url).json(&self.payload).send().await?)
    }
}

impl BsClientTrait for BsClientReqwestError{}

#[async_trait::async_trait]
impl BsClientTraitAsync<Response> for BsClientReqwestError {
    async fn send(&mut self) -> Result<Response, BsError> {
        Ok(futures::executor::block_on(self.client.post(&self.url).json(&self.payload).send())?)
    }
//     // ToDo: How do we handle errors? We had initially provided a generic
//     // for the error as well as the success side of the Result, but that
//     // came with a host of problems. What if someone implements this
//     // function in a way that generate more than two errors? If we allow
//     // a generic for the error type, what happens when someone switches
//     // backends? They will have to update their error match() statement
//     // at the call site. How do we solve this problem of allowed N error
//     // to be returned from a single function?
//     // For now, we are sticking with BsError and implementing From<> on
//     // it as necessary.
//     async fn send(&mut self) -> Result<Response, BsError> {
//         let payload = serde_json::to_string(&self.payload)?;
//         Ok(self.client.post(&self.url).body(payload).send().await?)
//     }
}

