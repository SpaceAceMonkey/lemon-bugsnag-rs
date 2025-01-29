#[cfg_attr(docsrs, doc(cfg(feature = "sync")))]
#[cfg(feature = "sync")]
/// Synchronous Ureq client for the BugSnag error reporting API.
pub mod blocking;