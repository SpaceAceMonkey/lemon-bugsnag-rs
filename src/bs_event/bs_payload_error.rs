use serde::Serialize;

use super::{bs_event_error::BsEventError, bs_notifier::BsNotifier};

#[derive(Default, Serialize)]
pub struct BsPayloadError {
    pub api_key: Option<String>,
    pub payload_version: String,
    pub notifier: BsNotifier,
    pub events: Vec<BsEventError>
}