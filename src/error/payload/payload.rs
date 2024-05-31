use serde::Serialize;

use super::{Event, Notifier};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Payload {
    pub api_key: Option<String>,
    pub payload_version: String,
    pub notifier: Notifier,
    pub events: Vec<Event>
}