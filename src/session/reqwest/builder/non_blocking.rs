use reqwest::ClientBuilder;

use crate::{client::builder::{sync_decider::ReqwestSessionDecider, BuilderOptions}, error::Error, session::{app::App, device::Device, notifier::Notifier, session::Session, session_count::SessionCount}};

pub struct ClientBuilderReqwestSessionAsync {
  pub client_builder: ClientBuilder,
  pub(crate) options: BuilderOptions,
  pub(crate) api_key: Option<String>,
  pub(crate) payload_version: String,
  pub(crate) notifier: Notifier,
  pub(crate) app: Option<App>,
  pub(crate) device: Option<Device>,
  pub(crate) sessions: Option<Vec<Session>>,
  pub(crate) session_count: Option<Vec<SessionCount>>,
}

// #[cfg(all(feature = "reqwest", feature = "async"))]
// impl BackendBuilderTrait<ReqwestSessionDecider, Error> for ClientBuilderReqwestSessionAsync {}