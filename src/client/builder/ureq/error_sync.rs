use ureq::AgentBuilder;

use crate::{client::builder::{BackendBuilderTrait, BuilderOptions}, event::{error_payload::error::Event, notifier::Notifier}};

#[cfg(all(feature = "ureq", feature = "sync"))]
pub struct ClientBuilderUreqErrorSync {
  pub client_builder: AgentBuilder,
  pub(crate) options: BuilderOptions,
  pub(crate) api_key: Option<String>,
  pub(crate) payload_version: String,
  pub(crate) notifier: Option<Notifier>,
  pub(crate) events: Option<Vec<Event>>,
}

// #[cfg(all(feature = "ureq", feature = "async"))]
// impl BackendBuilderTrait<ReqwestErrorAsync, Error> for ClientBuilderReqwestErrorAsync {
//   fn build(mut self) -> Result<ReqwestErrorAsync, Error> {

//   }
// }