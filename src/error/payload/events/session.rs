use serde::Serialize;
use crate::error::BuilderError;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub started_at: String,
    pub handled: i64,
    pub unhandled: i64
}

// TODO: We need to consider adding support for handled & unhandled fields in Session to
// our builders below
#[cfg(feature = "builders-when-all-public")]
impl Session {
    pub fn builder() -> SessionBuilder {
        SessionBuilder {
            id: None,
            started_at: None,
            events: None,
        }
    }
}

#[cfg(feature = "builders-when-all-public")]
pub struct SessionBuilder {
    pub id: Option<String>,
    pub started_at: Option<String>,
    pub events: Option<SessionEvent>
}

#[cfg(feature = "builders-when-all-public")]
impl SessionBuilder {
    pub fn set_id<'a>(&mut self, id: impl Into<Option<&'a str>>) -> &mut Self {
        self.id = id.into().map(|item| item.into());

        self
    }

    pub fn set_started_at<'a>(&mut self, started_at: impl Into<Option<&'a str>>) -> &mut Self {
        self.started_at = started_at.into().map(|item| item.into());

        self
    }

    pub fn set_events<'a>(&mut self, events: impl Into<Option<SessionEvent>>) -> &mut Self {
        self.events = events.into();

        self
    }

    pub fn build(&self) -> Result<Session, BuilderError> {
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
            Ok(Session {
                id: self.id.clone().unwrap(),
                started_at: self.started_at.clone().unwrap(),
                events: self.events.clone().unwrap(),
            })
        } else {
            Err(BuilderError::MissingField("Event Session Builder", missing_fields))
        }
    }
}