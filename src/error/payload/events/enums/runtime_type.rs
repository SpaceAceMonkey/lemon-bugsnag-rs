use std::fmt::{Display, Formatter, Result};

use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuntimeType {
    Android,
    BrowserJs,
    Cocoa,
    CSharp,
    ElectronNodeJs,
    ExpoJs,
    Go,
    Java,
    NodeJs,
    Php,
    Python,
    ReactNativeJs,
    Ruby
}

impl Display for RuntimeType {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let output = format!("{:?}", self).to_lowercase();

        write!(f, "{}", output)
    }
}

impl Serialize for RuntimeType {
    fn serialize<S>(&self, serializer: S) -> std::prelude::v1::Result<S::Ok, S::Error>
    where
        S: serde::Serializer
    {
        let output = format!("{:?}", self).to_lowercase();
        serializer.serialize_str(&output)
    }
}