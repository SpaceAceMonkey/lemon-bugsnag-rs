/// Struct which holds the data required to populate the `events -> app` key
/// of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::app::{App, AppBuilder};
/// ```
pub mod app;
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
/// Struct which holds the data required to populate the `events -> device`
/// key of the BugSnag error-reporting API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::device::{Device, DeviceBuilder};
/// ```
pub mod device;
pub mod event;
pub mod exception;
pub mod feature_flag;
pub mod request;
pub mod runtime_version;
pub mod session;
pub mod severity_reason_attribute;
pub mod severity_reason;
pub mod stack_trace_code;
pub mod stack_trace;
pub mod thread;
pub mod user;