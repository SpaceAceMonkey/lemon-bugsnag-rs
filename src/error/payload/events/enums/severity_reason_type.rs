use std::fmt;

use serde::Serialize;

/// Struct corresponding to the `events -> severity_reason -> type` key in the 
/// BugSnag error-reporting API payload. Represents the reason of a severity
/// error.
/// 
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::severity_reason_type::SeverityReasonType;
/// 
/// let severity_reason_type_variant = SeverityReasonType::StrictMode;
///
/// match severity_reason_type_variant {
///     SeverityReasonType::UnhandledException => () /* Not this one */,
///     SeverityReasonType::UnhandledError => () /* Not this one */,
///     SeverityReasonType::Log => () /* Not this one */,
///     SeverityReasonType::StrictMode => {
///         // Ah, here we go
///         // Do stuff...
///     },
///     _ => () // Catch-all for remaining variants
/// }
/// ```
#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
pub enum SeverityReasonType {
    /// Represents an UnhandledException severity reason type when an uncaught
    /// exception is discovered (generic)
    UnhandledException,
    /// Represents an UnhandledError severity reason type when an error is
    /// discovered (PHP specific)
    UnhandledError,
    /// Represents an Log severity reason type when a log message is sent 
    /// (generic)
    Log,
    /// Represents a Signal severity reason type when a "fatal" signal is 
    /// discovered (iOS specific)
    Signal,
    /// Represents a StrictMode severity reason type when a strictMode error is 
    /// discovered (Android specific)
    StrictMode,
    /// Represents an UnhandledPromiseRejection severity reason type when an
    /// Unhandled promise rejection is discovered (Android specific)
    UnhandledPromiseRejection,
    /// Represents a CallbackErrorIntercept severity reason type (NodeJs 
    /// specific)
    CallbackErrorIntercept,
    /// Represents an ErrorClass severity reason type when an exception with a 
    /// particular class is automatically sent (Ruby specific) 
    ErrorClass,
    /// Represents an ExceptionClass severity reason type when an exception with
    /// a particular class is automatically sent (Java specific) 
    ExceptionClass,
    /// Represents an UnhandledPanic severity reason type when a panic is 
    /// unhandled and crashes the app (Go Specific)
    UnhandledPanic,
    /// Represents an UnhandledErrorMiddleware severity reason type when an
    /// unhandled exception in ${Negroni} middleware have a default 
    ///severity:error
    UnhandledErrorMiddleware,
    /// Represents an UnhandledExceptionMiddleware severity reason type when an
    /// unhandled exception in ${Rack} middleware have a default severity:error
    UnhandledExceptionMiddleware,
    /// Represents an UserCallbackSetSeverity severity reason type whenever a 
    /// callback changes a report's severity (generic).
    UserCallbackSetSeverity,
    /// Represents a UserSpecifiedSeverity severity reason type when a severity
    /// is set through a manual notify call (generic).
    UserSpecifiedSeverity,
    /// Represents a HandledException severity reason type when a handled 
    /// exception is sent through (generic).
    HandledException,
    /// Represents a HandledError severity reason type when a handled error is 
    /// sent through (PHP).
    HandledError,
    /// Represents a HandledPanic severity reason type when panic is handled 
    /// through AutoNotify or Recover (Go specific).
    HandledPanic,
    /// Represents an UserContextSetSeverity severity reason type when a user 
    /// creates a context which changes the severity (Python specific).
    UserContextSetSeverity,
    /// Represents an AnrError severity reason type when an ANR is detected 
    /// (Android specific)
    AnrError,
    /// Represents an AppHang severity reason type when an app hang is detected
    /// (Cocoa specific).
    AppHang,
    /// Represents an OutOfMemory severity reason type when an app is terminated
    /// because it used too much memory (Cocoa specific).
    OutOfMemory,
    /// Represents a ThermalKill severity reason type when an app is terminated 
    /// because the device is overheating (Cocoa specific).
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