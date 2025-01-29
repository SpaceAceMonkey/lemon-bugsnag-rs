/// Contains [crate::error::reqwest::client::non_blocking::ReqwestErrorAsync],
/// which implements [ClientTraitAsync](crate::common::traits::client_trait_async::ClientTraitAsync),
/// allowing the user to retrieve a client that sends asynchronous requests to 
/// the BugSnag API.
/// 
/// ```
/// use lemon_bugsnag_rs::error::reqwest::client::non_blocking::ReqwestErrorAsync;
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "async")))]
#[cfg(feature = "async")]
pub mod non_blocking;

/// Contains [crate::error::reqwest::client::blocking::ReqwestErrorSync],
/// which implements [ClientTraitSync](crate::common::traits::client_trait_sync::ClientTraitSync),
/// allowing the user to retrieve a client that sends synchronous requests to 
/// the BugSnag API.
/// 
/// ```
/// use lemon_bugsnag_rs::error::reqwest::client::blocking::ReqwestErrorSync;
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "sync")))]
#[cfg(feature = "sync")]
pub mod blocking;