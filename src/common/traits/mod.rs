// The backend_builder, client_trait, and sync_decider mods are Covered by the
// at_least_one_client cfg() guard in lib.rs.
/// Implemented for structs that return backend-specific client builders.
pub mod backend_builder;
/// Supertrait for all networking backend clients.
pub mod client_trait;
#[cfg(feature = "async")]
/// Implemented for asynchronous networking clients.
pub mod client_trait_async;
#[cfg(feature = "sync")]
/// Implemented for synchronous networking clients.
pub mod client_trait_sync;
/// Implemented for builers that provide both synchronous and asynchronous
/// networking clients.
pub mod sync_decider;