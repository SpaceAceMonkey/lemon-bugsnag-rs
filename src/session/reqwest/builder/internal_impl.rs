use super::decider::ReqwestSessionDecider;
use crate::session::session_client_builder::SessionClientBuilder;

impl SessionClientBuilder {
    pub fn reqwest(&self) -> ReqwestSessionDecider {
        ReqwestSessionDecider {
            builder: self.clone(),
        }
    }
}
