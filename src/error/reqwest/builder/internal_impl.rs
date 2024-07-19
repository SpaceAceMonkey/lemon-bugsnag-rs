use super::decider::ReqwestErrorDecider;
use crate::error::error_client_builder_internal::ErrorClientBuilderInternal;

impl ErrorClientBuilderInternal {
    pub fn reqwest(&self) -> ReqwestErrorDecider {
        ReqwestErrorDecider {
            builder: self.clone(),
        }
    }
}
