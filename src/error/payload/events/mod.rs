/// Struct which holds the data required to populate the `events -> app` key
/// of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::{App, AppBuilder};
/// ```
pub mod app;
pub use app::{App, AppBuilder};

/// Struct which holds the enums required for various fields for the BugSnag 
/// error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::{
///   BinaryArch,
///   BreadcrumbType,
///   RuntimeType,
///   SeverityReasonType,
///   Severity
/// };
/// ```
pub mod enums;
/// Struct which holds the data required to populate the `events -> breadcrumb`
/// key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::breadcrumb::{
///   Breadcrumb, 
///   BreadcrumbBuilder
/// };
/// ```
pub mod breadcrumb;
pub use breadcrumb::{Breadcrumb, BreadcrumbBuilder};
/// Struct which holds the data required to populate the `events -> device`
/// key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::device::{Device, DeviceBuilder};
/// ```
pub mod device;
/// Struct and builder for error payload [crate::error::payload::events::event::Event]s.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::event::{Event, EventBuilder};
/// ```
pub mod event;
/// Struct which holds the data required to populate the `events -> exceptions`
/// key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::exception::{Exception, ExceptionBuilder};
/// ```
pub mod exception;
/// Struct which holds the data required to populate the `events -> 
/// feature_flag` key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::feature_flag::FeatureFlag;
/// ```
pub mod feature_flag;
/// Struct which holds the data required to populate the `events -> request` key
/// of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::request::{Request, RequestBuilder};
/// ```
pub mod request;
/// Struct which holds the data required to populate the `events -> device -> 
/// runtime_version` key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::runtime_version::{RuntimeVersion, RuntimeVersionBuilder};
/// ```
pub mod runtime_version;
/// Struct which holds the data required to populate the `events -> session` key
/// of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::session::{Session, SessionBuilder};
/// ```
pub mod session;
/// Struct which holds the data required to populate the `events -> 
/// severity_reason -> attributes` key of the BugSnag error-reporting API 
/// payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::severity_reason_attribute::{
///   SeverityReasonAttribute, 
///   SeverityReasonAttributeBuilder
/// };
/// ```
pub mod severity_reason_attribute;
/// Struct which holds the data required to populate the `events -> 
/// severity_reason` key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::severity_reason::{
///   SeverityReason, 
///   SeverityReasonBuilder
/// };
/// ```
pub mod severity_reason;
/// Struct which holds the data required to populate the `events -> stack_trace
/// -> code` key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::stack_trace_code::{
///   StackTraceCode, 
///   StackTraceCodeBuilder
/// };
/// ```
pub mod stack_trace_code;
/// Struct which holds the data required to populate the `events -> stack_trace`
/// key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::stack_trace::{
///   StackTrace, 
///   StackTraceBuilder
/// };
/// ```
pub mod stack_trace;
/// Struct which holds the data required to populate the `events -> threads`
/// key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::thread::{
///   Thread, 
///   ThreadBuilder
/// };
/// ```
pub mod thread;
/// Struct which holds the data required to populate the `events -> user`
/// key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::user::{
///   User,
///   UserBuilder
/// };
/// ```
pub mod user;