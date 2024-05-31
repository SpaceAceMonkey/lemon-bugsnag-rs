use reqwest::ClientBuilder;

use crate::{common::builder::builder_options::BuilderOptions, session::{app::App, payload::{device::Device, notifier::Notifier, session_count::SessionCount, sessions::Session}}};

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