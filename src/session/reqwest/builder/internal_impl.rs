use super::decider::ReqwestSessionDecider;
use crate::session::session_client_builder_internal::SessionClientBuilderInternal;

impl SessionClientBuilderInternal {
    pub fn reqwest(&self) -> ReqwestSessionDecider {
        ReqwestSessionDecider {
            builder: self.clone(),
        }
    }
}
