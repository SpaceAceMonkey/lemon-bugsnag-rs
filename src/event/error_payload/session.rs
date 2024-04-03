use std::thread::Builder;

use serde::Serialize;
use crate::{error::{BuilderError, Error}, event::session::Session};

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
            id: None,
            started_at: None,
            events: None,
        }
    }
}

#[cfg(feature = "builders-when-all-public")]
pub struct EventSessionBuilder {
    pub id: Option<String>,
    pub started_at: Option<String>,
    pub events: Option<EventSessionEvent>
}

#[cfg(feature = "builders-when-all-public")]
impl EventSessionBuilder {
    pub fn set_id<'a>(&mut self, id: impl Into<Option<&'a str>>) -> &mut Self {
        self.id = id.into().map(|item| item.into());

        self
    }

    pub fn set_started_at<'a>(&mut self, started_at: impl Into<Option<&'a str>>) -> &mut Self {
        self.started_at = started_at.into().map(|item| item.into());

        self
    }

    pub fn set_events<'a>(&mut self, events: impl Into<Option<EventSessionEvent>>) -> &mut Self {
        self.events = events.into();

        self
    }

    pub fn build(&self) -> Result<EventSession, BuilderError> {
        let mut missing_fields: Vec<&str> = Vec::new();

        if self.id.is_none() {
            missing_fields.push("id");
        }

        if self.started_at.is_none() {
            missing_fields.push("started_at");
        }

        if self.events.is_none() {
            missing_fields.push("events");
        }

        if missing_fields.len() == 0 {
            Ok(EventSession {
                id: self.id.clone().unwrap(),
                started_at: self.started_at.clone().unwrap(),
                events: self.events.clone().unwrap(),
            })
        } else {
            Err(BuilderError::MissingField("Event Session Builder", missing_fields))
        }
    }
}

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
pub struct EventSessionEvent {
    pub handled: i64,
    pub unhandled: i64
}