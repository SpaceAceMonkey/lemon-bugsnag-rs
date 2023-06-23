use super::{bs_client_builder::BsClientBuilder, bs_client_trait::{self, BsClientTrait}, bs_client_type::BsClientType};

#[derive(Debug)]
pub struct BsErrorClient {
    client_type: BsClientType,
    pub host: String
}

impl BsErrorClient {
    // pub fn builder() -> BsClientBuilder {
    //     todo!()
    // }
}

impl BsErrorClient {
    fn new() -> BsErrorClient {
        BsErrorClient { client_type: BsClientType::Error, host: "http://notify.bugsnag.com/".into() }
    }
}

impl BsClientTrait for BsErrorClient {
    // ToDo: Return Strings instead of &strs?
    fn get_host(&self) -> &str {
        &self.host
    }

    fn set_host(
        &mut self,
        host: impl Into<String>
    ) -> &mut Self {
        self.host = host.into();

        self
    }

    fn get_port() -> usize {
        todo!()
    }
}