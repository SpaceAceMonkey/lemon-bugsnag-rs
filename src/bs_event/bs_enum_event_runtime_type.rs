use std::fmt::{Display, Formatter, Result};

#[derive(Clone, Debug)]
pub enum BsEnumEventRuntimeType {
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

impl Display for BsEnumEventRuntimeType {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let output = format!("{:?}", self).to_lowercase();

        write!(f, "{}", output)
    }
}