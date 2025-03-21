use std::fmt::{Display, Formatter, Result};

use serde::Serialize;

/// Struct corresponding to the `events -> exception -> runtime_type` key
/// in the BugSnag error-reporting API payload. Represents the runtime where
/// the error originates from
///
///
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::RuntimeType;
///
/// let runtime_type_variant = RuntimeType::NodeJs;
///
/// match runtime_type_variant {
///     RuntimeType::Android => () /* Not this one */,
///     RuntimeType::Cocoa => () /* Not this one */,
///     RuntimeType::Go => () /* Not this one */,
///     RuntimeType::NodeJs => {
///         // Ah, here we go
///         // Do stuff...
///     },
///     _ => () // Catch-all for remaining variants
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RuntimeType {
    /// Represents the Android Runtime Type
    Android,
    /// Represents the BrowserJs Runtime Type
    BrowserJs,
    /// Represents the Cocoa Runtime Type
    Cocoa,
    /// Represents the CSharp Runtime Type
    CSharp,
    /// Represents the ElectronNodeJs Runtime Type
    ElectronNodeJs,
    /// Represents the ExpoJs Runtime Type
    ExpoJs,
    /// Represents the Go Runtime Type
    Go,
    /// Represents the Java Runtime Type
    Java,
    /// Represents the NodeJs Runtime Type
    NodeJs,
    /// Represents the Php Runtime Type
    Php,
    /// Represents the Python Runtime Type
    Python,
    /// Represents the ReactNativeJs Runtime Type
    ReactNativeJs,
    /// Represents the Ruby Runtime Type
    Ruby,
}

impl Display for RuntimeType {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let output = format!("{:?}", self).to_lowercase();

        write!(f, "{}", output)
    }
}

impl Serialize for RuntimeType {
    fn serialize<S>(
        &self,
        serializer: S,
    ) -> std::prelude::v1::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let output = format!("{:?}", self).to_lowercase();
        serializer.serialize_str(&output)
    }
}
