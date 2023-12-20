use std::fmt;

use serde::Serialize;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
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