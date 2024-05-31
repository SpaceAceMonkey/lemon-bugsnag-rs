use serde::Serialize;

use crate::session::app::App;

use super::{device::Device, notifier::Notifier, session_count::SessionCount, sessions::Session};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub (crate) struct Payload {
  pub notifier: Notifier,
  pub app: Option<App>,
  pub device: Option<Device>,
  pub sessions: Option<Vec<Session>>,
  pub session_counts: Option<Vec<SessionCount>>,
}