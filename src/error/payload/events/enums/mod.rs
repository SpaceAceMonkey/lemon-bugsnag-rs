/// Enum which holds the possible combinations of the architecture of the 
/// running binaries.
///
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::BinaryArch;
/// ```
pub mod binary_arch;
pub use binary_arch::BinaryArch;
/// Enum which holds the possible combinations breadcrumb types used to add
/// context to an error.
///
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::BreadcrumbType;
/// ```
pub mod breadcrumb_type;
pub use breadcrumb_type::BreadcrumbType;
/// Enum which holds the possible combinations of runtime types used to 
/// represent the runtime where the error originates from.
///
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::RuntimeType;
/// ```
pub mod runtime_type;
pub use runtime_type::RuntimeType;
/// Enum which holds the possible combinations of severity reason types used to 
/// determine the severity reason of an error.
///
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::SeverityReasonType;
/// ```
pub mod severity_reason_type;
pub use severity_reason_type::SeverityReasonType;
/// Enum which holds the possible combinations of severity used to determine the
/// severity reason of an error.
///
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::Severity;
/// ```
pub mod severity;
pub use severity::Severity;