#[cfg_attr(docsrs, doc(cfg(feature = "sync")))]
#[cfg(feature = "sync")]
/// Synchronous Ureq client for the BugSnag error reporting API.
///
/// ```
/// use lemon_bugsnag_rs::session::ureq::client::blocking::{
///     UreqSessionSync
/// };
/// ```
pub mod blocking;
