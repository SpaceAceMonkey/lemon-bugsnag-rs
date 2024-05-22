use std::fmt;

use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum EventSeverity {
    Info,
    Warning,
    Error
}

impl fmt::Display for EventSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let output = format!("{:?}", self).to_lowercase();

        write!(f, "{}", output)
    }
}

impl Serialize for EventSeverity {
    fn serialize<S>(&self, serializer: S) -> std::prelude::v1::Result<S::Ok, S::Error>
    where
        S: serde::Serializer
    {
        let output = format!("{:?}", self).to_lowercase();

        serializer.serialize_str(&output)
    }
}