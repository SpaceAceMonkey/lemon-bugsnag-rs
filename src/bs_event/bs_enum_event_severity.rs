use std::fmt;

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub enum BsEnumEventSeverity {
    Info,
    Warning,
    Error
}

impl fmt::Display for BsEnumEventSeverity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let output = format!("{:?}", self).to_lowercase();

        write!(f, "{}", output)
    }
}