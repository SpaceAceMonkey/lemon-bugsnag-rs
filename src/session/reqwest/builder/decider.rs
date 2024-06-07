use crate::{common::{builder::client_builder_internal::ClientBuilderInternal, traits::sync_decider::SyncDeciderInternal}, session::session_client_builder_internal::SessionClientBuilderInternal};
use super::non_blocking::ClientBuilderReqwestSessionAsync;
use reqwest::ClientBuilder as ReqwestClientBuilder;

pub struct ReqwestSessionDecider {
  pub(crate) builder: SessionClientBuilderInternal
}

impl ReqwestSessionDecider {
  #[cfg(feature = "async")]
  fn non_blocking(self) -> ClientBuilderReqwestSessionAsync {
      ClientBuilderReqwestSessionAsync {
          client_builder: ReqwestClientBuilder::default(),
          options: self.builder.options.clone(),
          api_key: self.builder.api_key.clone(),
          payload_version: self.builder.payload_version_override.clone().unwrap_or(
            self.builder.payload_version.clone()
          ),
          notifier: todo!(),
          app: todo!(),
          device: todo!(),
          sessions: todo!(),
          session_count: todo!(),
      }
  }
}