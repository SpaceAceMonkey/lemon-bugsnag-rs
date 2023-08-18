// use crate::bs_client::{bs_client_trait::BsClientTrait, bs_client_type::BsClientType, bs_error_client::BsErrorClient, bs_client_reqwest_session::BsSessionClient};


// struct BsBackendBuilder;

// impl BsBackendBuilder {
//     fn build(self) -> Box<dyn BsClientTrait> {
//         match self.client_type {
//             BsClientType::Error => Box::new(BsErrorClient { client_type: self.client_type, host: self.host, port: self.port, endpoint: self.endpoint, headers: self.headers }),
//             BsClientType::Session => Box::new(BsSessionClient { client_type: self.client_type, host: self.host, port: self.port, endpoint: self.endpoint, headers: self.headers }),
//         }
//     }
// }