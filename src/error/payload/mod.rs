mod payload;
pub (crate) use payload::Payload;
/// Struct which holds the data required to populate the `events`
/// key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::{
///   app, 
///   enums, 
///   breadcrumb, 
///   device, 
///   event, 
///   exception, 
///   feature_flag, 
///   request, 
///   runtime_version, 
///   session, 
///   severity_reason_attribute, 
///   severity_reason, 
///   stack_trace_code, 
///   stack_trace, 
///   thread, 
///   user
/// };
/// ```
pub mod events;
pub use events::event::Event;
/// Struct which holds the data required to populate the `notifier`
/// key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::notifier::{
///   dependency, 
///   notifier
/// };
/// ```
pub mod notifier;
pub use notifier::notifier::Notifier;