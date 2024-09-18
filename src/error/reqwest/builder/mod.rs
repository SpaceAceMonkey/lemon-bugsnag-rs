#[cfg(feature = "async")]
pub mod non_blocking;
#[cfg(feature = "sync")]
pub mod blocking;
// Covered by the at_least_one_client cfg() guard in lib.rs.
pub mod decider;
mod internal_impl;