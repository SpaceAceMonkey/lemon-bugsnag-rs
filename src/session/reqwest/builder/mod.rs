#[cfg(feature = "async")]
pub mod non_blocking;
#[cfg(feature = "sync")]
pub mod blocking;
mod decider;