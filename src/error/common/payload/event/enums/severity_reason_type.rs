use std::fmt;

use serde::Serialize;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
pub enum SeverityReasonType {
    UnhandledException,
    UnhandledError,
    Log,
    Signal,
    StrictMode,
    UnhandledPromiseRejection,
    CallbackErrorIntercept,
    ErrorClass,
    ExceptionClass,
    UnhandledPanic,
    UnhandledErrorMiddleware,
    UserCallbackSetSeverity,
    UserSpecifiedSeverity,
    HandledException,
    HandledError,
    HandledPanic,
    UserContextSetSeverity,
    AnrError,
    AppHang,
    OutOfMemory,
    ThermalKill
}

impl fmt::Display for SeverityReasonType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let output = format!("{:?}", self);
        let mut output_string =
            output[0..1].to_lowercase();
        output_string.push_str(&output[1..].to_string());

        write!(f, "{}", output_string)
    }
}