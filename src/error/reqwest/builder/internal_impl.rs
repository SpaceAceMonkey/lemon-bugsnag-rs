use super::decider::ReqwestErrorDecider;
use crate::error::error_client_builder::ErrorClientBuilder;

impl ErrorClientBuilder {
    pub fn reqwest(&self) -> ReqwestErrorDecider {
        ReqwestErrorDecider {
            builder: self.clone(),
        }
    }
}
