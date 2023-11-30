use reqwest::{Request, Client, Response, Error};

use crate::{bs_builder::bs_backend_builder_trait::BsBackendBuilderTrait, bs_event::bs_payload_error::BsPayloadError, bs_error::bs_error::BsError};
use super::{bs_client_trait::BsClientTrait, bs_client_type::BsClientType};


// ToDo: Abstract into a struct that can be shared
// between the sync and async clients?
pub struct BsClientReqwestError {
    pub url: String,
    pub client: Client,
    pub payload: BsPayloadError
}

// impl BsClientTrait<Response> for BsClientReqwestError {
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
//     // fn send(&mut self) -> Result<Response, BsError> {
//     //     let payload = serde_json::to_string(&self.payload)?;
//     //     // ToDo: async-trait crate? How else to handle asynchronous
//     //     // code in our trait functions?
//     //     println!("Url: {:?}", self.url);
//     //     Ok(futures::executor::block_on(self.client.post(&self.url).body(payload).send())?)
//     // }
// }

impl BsClientTrait<reqwest::blocking::Response> for BsClientReqwestError {
    fn send_sync(&mut self) -> Result<reqwest::blocking::Response, BsError> {
        let mut client = reqwest::blocking::Client::new();
println!("Posting to {}", self.url);
        Ok(client.post(self.url.clone())
        .header("Bugsnag-Payload-Version", "5")
        .header("Bugsnag-Api-Key", "API_KEY")
        .header("Bugsnag-Sent-At", "2023-11-15T19:03:27+0000")
        .json(&self.payload).send()?)
    }
}