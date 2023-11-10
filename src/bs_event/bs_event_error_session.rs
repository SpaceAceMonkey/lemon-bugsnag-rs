use serde::Serialize;

use crate::bs_common::bs_session::BsSession;

use super::bs_event_error_session_event::BsEventErrorSessionEvent;

#[derive(Clone, Serialize)]
pub struct BsEventErrorSession {
    // ToDo: Flatten into main struct when serializing
    common: BsSession,
    events: BsEventErrorSessionEvent
}