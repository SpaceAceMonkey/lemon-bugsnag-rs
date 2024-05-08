use serde::Serialize;

use crate::event::notifier::Notifier;

use super::error::Event;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payload {
    pub api_key: Option<String>,
    pub payload_version: String,
    pub notifier: Notifier,
    pub events: Vec<Event>
}