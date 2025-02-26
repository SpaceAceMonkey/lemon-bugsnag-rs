mod payload;
pub (crate) use payload::Payload;
/// Struct which holds the data required to populate the `events`
/// key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::{
///   app, 
///   breadcrumb, 
///   device, 
///   enums, 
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
pub use events::breadcrumb::{Breadcrumb, BreadcrumbBuilder};
pub use events::device::{Device, DeviceBuilder};
pub use events::enums::{
    BinaryArch, BreadcrumbType, RuntimeType
    , SeverityReasonType, Severity
};
pub use events::event::{Event, EventBuilder};
pub use events::exception::{Exception, ExceptionBuilder};
pub use events::feature_flag::FeatureFlag;
pub use events::request::{Request, RequestBuilder};
pub use events::severity_reason::{SeverityReason, SeverityReasonBuilder};
pub use events::stack_trace::{StackTrace, StackTraceBuilder};
pub use events::thread::{Thread, ThreadBuilder};
pub use events::user::{User, UserBuilder};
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