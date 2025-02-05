/// Contains the [Session] and [SessionBuilder] structs.
/// 
/// ```
/// use lemon_bugsnag_rs::session::payload::sessions::session::{
///     Session,
///     SessionBuilder
/// };
/// ```
pub mod session;
pub use session::Session;
pub mod user;
pub use user::User;