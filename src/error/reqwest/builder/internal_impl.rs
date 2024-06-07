use crate::error::error_client_builder_internal::ErrorClientBuilderInternal;
use super::decider::ReqwestErrorDecider;
use crate::common::traits::sync_decider::SyncDeciderInternal;

impl ErrorClientBuilderInternal {
  pub fn reqwest(self) -> ReqwestErrorDecider {
      ReqwestErrorDecider {
          internal: SyncDeciderInternal {
              builder: self.clone(),
          },
      }
  }
}