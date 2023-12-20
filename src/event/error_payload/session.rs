use serde::Serialize;
use crate::event::session::Session;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
pub struct EventSession {
    // ToDo: Flatten into main struct when serializing
    pub common: Session,
    pub events: SessionEvent
}

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
pub struct SessionEvent {
    pub handled: i64,
    pub unhandled: i64
}