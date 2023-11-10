use std::fmt::{Display, Formatter, Result};

use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub enum BsEnumEventErrorBreadcrumbType {
    Navigation,
    Request,
    Process,
    Log,
    User,
    State,
    Error,
    Manual
}

impl Display for BsEnumEventErrorBreadcrumbType {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let output = format!("{:?}", self).to_lowercase();

        write!(f, "{}", output)
    }
}