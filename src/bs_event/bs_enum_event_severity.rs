use std::fmt;

#[derive(Clone, Debug)]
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