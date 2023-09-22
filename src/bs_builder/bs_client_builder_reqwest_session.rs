use reqwest::ClientBuilder;

use crate::{bs_client::bs_client_trait::BsClientTrait, bs_error::bs_error::BsError};

use super::{bs_backend_builder_trait::BsBackendBuilderTrait, bs_client_builder_options::BsClientBuilderOptions};

pub struct BsClientBuilderReqwestSession {
    pub options: BsClientBuilderOptions
}

impl BsBackendBuilderTrait for BsClientBuilderReqwestSession {
    fn build(&mut self) -> Result<Box<dyn BsClientTrait>, BsError> {
        // Build URL, etc.

        // Here is where we decide whether to create an error()
        // client or a session client.
        todo!()
    }
}