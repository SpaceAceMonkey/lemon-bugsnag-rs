use serde::Serialize;
use crate::event::session::Session;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EventSession {
    pub id: String,
    pub started_at: String,
    pub events: EventSessionEvent
}

#[cfg(feature = "builders-when-all-public")]
impl EventSession {
    pub fn builder() -> EventSessionBuilder {
        EventSessionBuilder {
            event_session: EventSession {
                id: String::default(),
                started_at: String::default(),
                events:  EventSessionEvent {
                    handled: 0,
                    unhandled: 0,
                }
            },
            id: None,
            started_at: None,
            events: None,
        }
    }
}

#[cfg(feature = "builders-when-all-public")]
pub struct EventSessionBuilder {
    pub event_session: EventSession,
    pub id: Option<String>,
    pub started_at: Option<String>,
    pub events: Option<EventSessionEvent>
}

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
pub struct EventSessionEvent {
    pub handled: i64,
    pub unhandled: i64
}