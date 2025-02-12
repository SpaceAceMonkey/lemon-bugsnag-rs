/// Provides the [ReqwestSessionSync](crate::session::reqwest::client::blocking::ReqwestSessionSync)
/// struct, which uses a synchonous Reqwest client to talk to the BugSnag
/// sessions API.
/// 
/// ```
/// use lemon_bugsnag_rs::session::reqwest::client::blocking::{
///     ReqwestSessionSync
/// };
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "sync")))]
#[cfg(feature = "sync")]
pub mod blocking;
/// Provides the [ReqwestSessionAsync](crate::session::reqwest::client::non_blocking::ReqwestSessionAsync)
/// struct, which uses an asynchonous Reqwest client to talk to the BugSnag
/// sessions API.
/// 
/// ```
/// use lemon_bugsnag_rs::session::reqwest::client::non_blocking::{
///     ReqwestSessionAsync
/// };
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "async")))]
#[cfg(feature = "async")]
pub mod non_blocking;
