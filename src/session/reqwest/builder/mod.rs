#[cfg_attr(docsrs, doc(cfg(feature = "async")))]
#[cfg(feature = "async")]
pub mod non_blocking;
#[cfg_attr(docsrs, doc(cfg(feature = "sync")))]
#[cfg(feature = "sync")]
pub mod blocking;
#[cfg_attr(docsrs, doc(cfg(any(feature = "async", feature = "sync"))))]
#[cfg(any(feature = "sync", feature = "async"))]
pub mod decider;