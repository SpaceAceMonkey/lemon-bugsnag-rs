use serde::Serialize;

use super::{bs_event_error::BsEventError, bs_notifier::BsNotifier};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BsPayloadError {
    pub api_key: Option<String>,
    pub payload_version: String,
    pub notifier: BsNotifier,
    pub events: Vec<BsEventError>
}