use std::fmt::{Display, Formatter, Result};

use serde::Serialize;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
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