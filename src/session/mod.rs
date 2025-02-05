/// Struct which holds the data for the BugSnag session API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::session::payload::{
///   app,
///   device,
///   notifier,
///   sessions,
///   session_counts
/// };
/// ```
pub mod payload;
#[cfg_attr(docsrs, doc(cfg(feature = "reqwest")))]
#[cfg(feature = "reqwest")]
pub mod reqwest;
pub mod session_client_builder;
#[cfg_attr(docsrs, doc(cfg(feature = "ureq")))]
#[cfg(feature = "ureq")]
pub mod ureq;
