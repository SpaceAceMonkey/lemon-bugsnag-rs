/// Contains the [SessionCount]
/// and [SessionCountBuilder]
///
/// ```
/// use lemon_bugsnag_rs::session::payload::session_counts::session_count::{
///     SessionCount,
///     SessionCountBuilder
/// };
/// ```
pub mod session_count;
pub use session_count::SessionCount;
#[cfg(feature = "optional-builders")]
pub use session_count::SessionCountBuilder;
