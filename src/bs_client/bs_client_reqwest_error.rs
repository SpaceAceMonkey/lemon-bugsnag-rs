use reqwest::{Request, Client};

use crate::{bs_builder::bs_backend_builder_trait::BsBackendBuilderTrait, bs_event::bs_payload_error::BsPayloadError};
use super::{bs_client_trait::BsClientTrait, bs_client_type::BsClientType, bs_error_client::BsErrorClient};


pub struct BsClientReqwestError {
    pub url: String,
    pub client: Client,
    pub payload: BsPayloadError
}

impl BsClientTrait for BsClientReqwestError {
    fn send(&mut self) -> Result<(),()> {
        todo!()
    }
}