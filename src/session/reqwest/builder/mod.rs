#[cfg(feature = "async")]
pub mod non_blocking;
#[cfg(feature = "sync")]
pub mod blocking;
pub mod decider;
mod internal_impl;