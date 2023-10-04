use reqwest::{ClientBuilder, Client};

use crate::{bs_client::{bs_client_trait::BsClientTrait, bs_client_reqwest_error::BsClientReqwestError}, bs_error::bs_error::BsError};

use super::{bs_backend_builder_trait::BsBackendBuilderTrait, bs_client_builder_options::BsClientBuilderOptions};

pub struct BsClientBuilderReqwestSession {
    pub client_or_builder: ClientBuilder,
    pub options: BsClientBuilderOptions
}

impl BsBackendBuilderTrait<BsClientReqwestError, ClientBuilder> for BsClientBuilderReqwestSession {
    fn client_or_builder(&self) -> ClientBuilder {
        self.client_or_builder
    }

    fn build(mut self) -> Result<BsClientReqwestError, BsError> {
        // Build URL, etc.

        // Here is where we decide whether to create an error()
        // client or a session client.
        todo!()
    }
}