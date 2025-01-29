/// Provides [crate::error::reqwest::builder::blocking::ClientBuilderReqwestErrorSync],
/// which implements [BackendBuilderTraitSync](crate::common::traits::backend_builder_trait_sync::BackendBuilderTraitSync),
/// allowing the user to retrieve a blocking network client for use with the
/// BugSnag API.
/// 
/// ```
/// use lemon_bugsnag_rs::error::reqwest::builder::blocking::ClientBuilderReqwestErrorSync;
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "sync")))]
#[cfg(feature = "sync")]
pub mod blocking;
/// Contains the [crate::error::reqwest::builder::decider::ReqwestErrorDecider]
/// struct, which allows the user to select between blocking (synchronous), and
/// non-blocking (asynchronous) networking backends.
/// 
/// ```
/// use lemon_bugsnag_rs::error::reqwest::builder::decider::ReqwestErrorDecider;
/// ```
pub mod decider;
/// Provides [crate::error::reqwest::builder::non_blocking::ClientBuilderReqwestErrorAsync],
/// which implements [BackendBuilderTraitAsync](crate::common::traits::backend_builder_trait_async::BackendBuilderTraitAsync),
/// allowing the user to retrieve a non-blocking network client for use with
/// the BugSnag API.
/// 
/// ```
/// use lemon_bugsnag_rs::error::reqwest::builder::non_blocking::ClientBuilderReqwestErrorAsync;
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "async")))]
#[cfg(feature = "async")]
pub mod non_blocking;
