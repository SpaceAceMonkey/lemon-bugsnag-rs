// The backend_builder, client_trait, and sync_decider mods are Covered by the
// at_least_one_client cfg() guard in lib.rs.
/// Implemented for structs that return backend-specific client builders.
/// # Example import
/// 
/// ```
/// use lemon_bugsnag_rs::common::traits::backend_builder::{
///     BackendBuilderTrait,
/// };
/// ```
pub mod backend_builder;
#[cfg(feature = "async")]
/// Implemented for asynchronous networking clients.
/// 
/// # Example import
/// ```
/// use lemon_bugsnag_rs::common::traits::client_trait_async::{
///     ClientTraitAsync,
/// };
/// ```
pub mod client_trait_async;
#[cfg(feature = "sync")]
/// Implemented for synchronous networking clients.
/// 
/// # Example import
/// ```
/// use lemon_bugsnag_rs::common::traits::client_trait_sync::{
///     ClientTraitSync,
/// };
/// ```
pub mod client_trait_sync;

#[cfg(feature = "sync")]
/// Implemented for intermediate builder types for builders that offer both
/// synchronous and asynchronous clients. See
/// [crate::error::reqwest::builder::decider::ReqwestErrorDecider].
/// 
/// # Example import
/// ```
/// use lemon_bugsnag_rs::common::traits::builder_trait_sync::{
///     BuilderTraitSync,
/// };
/// ```
pub mod builder_trait_sync;
#[cfg(feature = "async")]
/// Implemented for intermediate builder types for builders that offer both
/// synchronous and asynchronous clients. See
/// [crate::error::reqwest::builder::decider::ReqwestErrorDecider].
/// 
/// # Example import
/// ```
/// use lemon_bugsnag_rs::common::traits::builder_trait_async::{
///     BuilderTraitAsync,
/// };
/// ```
pub mod builder_trait_async;
