// use crate::common::{builder::client_builder_internal::ClientBuilderInternal, traits::sync_decider::SyncDeciderInternal};
// use super::non_blocking::ClientBuilderReqwestSessionAsync;
// use reqwest::ClientBuilder as ReqwestClientBuilder;

// // TODO: Is ReqwestSessionDecider the correct name?
// pub struct ReqwestSessionDecider {
//   pub(crate) internal: SyncDeciderInternal
// }

// impl ReqwestSessionDecider {
//   #[cfg(feature = "async")]
//   fn non_blocking(self) -> ClientBuilderReqwestSessionAsync {
//       ClientBuilderReqwestSessionAsync {
//           client_builder: ReqwestClientBuilder::default(),
//           options: self.builder.options,
//           api_key: self.builder.api_key,
//           payload_version: self.builder.payload_version,
//           notifier: todo!(),
//           app: todo!(),
//           device: todo!(),
//           sessions: todo!(),
//           session_count: todo!(),
//       }
//   }
// }