/// Contains the [SessionCount](crate::session::payload::session_counts::session_count::SessionCount)
/// and [SessionCountBuilder](crate::session::payload::session_counts::session_count::SessionCountBuilder) structs.
///
/// ```
/// use lemon_bugsnag_rs::session::payload::session_counts::session_count::{
///     SessionCount,
///     SessionCountBuilder
/// };
/// ```
pub mod session_count;
pub use session_count::SessionCount;
