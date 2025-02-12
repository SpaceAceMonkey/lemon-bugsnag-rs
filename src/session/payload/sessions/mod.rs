/// Contains the [Session] and
/// [SessionBuilder](crate::session::payload::sessions::session::SessionBuilder) structs.
/// 
/// ```
/// use lemon_bugsnag_rs::session::payload::sessions::session::{
///     Session,
///     SessionBuilder
/// };
/// ```
pub mod session;
pub use session::Session;
/// Container the [User] and
/// [UserBuilder](crate::session::payload::sessions::user::User) structs.
/// 
/// ```
/// use lemon_bugsnag_rs::session::payload::sessions::user::{
///     User,
///     UserBuilder
/// };
/// ```
pub mod user;
pub use user::User;