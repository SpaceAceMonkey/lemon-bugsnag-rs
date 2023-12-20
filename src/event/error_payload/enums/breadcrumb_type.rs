use std::fmt::{Display, Formatter, Result};

use serde::Serialize;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
pub enum BreadcrumbType {
    Navigation,
    Request,
    Process,
    Log,
    User,
    State,
    Error,
    Manual
}

impl Display for BreadcrumbType {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let output = format!("{:?}", self).to_lowercase();

        write!(f, "{}", output)
    }
}