/// Struct which holds the data required to populate the `device` key of the
/// BugSnag session API payload.
///
/// ```
/// use lemon_bugsnag_rs::session::payload::device::{Device, DeviceBuilder};
/// ```
pub mod device;
pub use device::Device;
#[cfg(feature = "optional-builders")]
pub use device::DeviceBuilder;
/// Struct which holds the data required to populate the `device ->
/// runtime_version` key of the BugSnag session API payload.
///
/// ```
/// use lemon_bugsnag_rs::session::payload::device::{
///   RuntimeVersion, RuntimeVersionBuilder
/// };
/// ```
pub mod runtime_version;
pub use runtime_version::RuntimeVersion;
#[cfg(feature = "optional-builders")]
pub use runtime_version::RuntimeVersionBuilder;
