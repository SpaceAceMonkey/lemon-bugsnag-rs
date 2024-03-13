use serde::Serialize;
use crate::event::session::Session;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
pub struct EventSession {
    #[serde(flatten)]
    pub common: Session,
    pub events: EventSessionEvent
}

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
pub struct EventSessionEvent {
    pub handled: i64,
    pub unhandled: i64
}