use std::fmt::{Display, Formatter, Result};

use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq)]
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

impl Serialize for BreadcrumbType {
    fn serialize<S>(&self, serializer: S) -> std::prelude::v1::Result<S::Ok, S::Error>
    where
        S: serde::Serializer
    {
        let output = format!("{:?}", self).to_lowercase();
        serializer.serialize_str(&output)
    }
}