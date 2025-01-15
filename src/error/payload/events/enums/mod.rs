/// Enum which holds the possible combinations of the architecture of the 
/// running binaries.
///
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::binary_arch::BinaryArch;
/// ```
pub mod binary_arch;
/// Enum which holds the possible combinations breadcrumb types used to add
/// context to an error.
///
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::breadcrumb_type::BreadcrumbType;
/// ```
pub mod breadcrumb_type;
/// Enum which holds the possible combinations of runtime types used to 
/// represent the runtime where the error originates from.
///
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::runtime_type::RuntimeType;
/// ```
pub mod runtime_type;
/// Enum which holds the possible combinations of severity reason types used to 
/// determine the severity reason of an error.
///
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::severity_reason_type::SeverityReasonType;
/// ```
pub mod severity_reason_type;
/// Enum which holds the possible combinations of severity used to determine the
/// severity reason of an error.
///
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::severity::Severity;
/// ```
pub mod severity;