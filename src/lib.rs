#[cfg(any(feature = "error-client", feature = "session-client"))]
pub mod common;
#[cfg(feature = "error-client")]
pub mod error;
// pub use crate::error::payload::events::enums::severity::Severity;
#[cfg(feature = "session-client")]
pub mod session;
// mod main;