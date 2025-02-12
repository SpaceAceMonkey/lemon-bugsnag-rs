/// Provides the [ClientBuilderReqwestSessionAsync](crate::session::reqwest::builder::non_blocking::ClientBuilderReqwestSessionAsync)
/// struct, which allows the user to build a fully configured synchronous
/// Reqwest client for the BugSnag sessions API.
/// 
/// ```
/// use lemon_bugsnag_rs::session::reqwest::builder::non_blocking::{
///     ClientBuilderReqwestSessionAsync
/// };
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "async")))]
#[cfg(feature = "async")]
pub mod non_blocking;
/// Provides the [ClientBuilderReqwestSessionSync](crate::session::reqwest::builder::blocking::ClientBuilderReqwestSessionSync)
/// struct, which allows the user to build a fully configured asynchronous
/// Reqwest client for the BugSnag sessions API.
/// 
/// ```
/// use lemon_bugsnag_rs::session::reqwest::builder::blocking::{
///     ClientBuilderReqwestSessionSync
/// };
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "sync")))]
#[cfg(feature = "sync")]
pub mod blocking;
/// Contains the [ReqwestSessionDecider](crate::session::reqwest::builder::decider::ReqwestSessionDecider)
/// struct, which allows the user to select between blocking (synchronous), and
/// non-blocking (asynchronous) networking backends.
/// 
/// ```
/// use lemon_bugsnag_rs::session::reqwest::builder::decider::ReqwestSessionDecider;
/// ```
#[cfg_attr(docsrs, doc(cfg(any(feature = "async", feature = "sync"))))]
#[cfg(any(feature = "sync", feature = "async"))]
pub mod decider;