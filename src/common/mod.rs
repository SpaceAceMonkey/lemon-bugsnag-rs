/// This module exports structs and traits that are shared by Error and Session
/// clients.
/// 
/// # Example imports
/// ```
/// use lemon_bugsnag_rs::common::builder::{
///     client_builder,
///     error
/// };
/// ```
pub mod builder;
/// Structs and Enums common to multiple types of client.
/// 
/// # Example imports
/// ```
/// use lemon_bugsnag_rs::common::client::{
///     client_type
/// };
/// ```
pub mod client;
pub(crate) mod cobbler;
/// Structs and code related to error-handling, with a focus on being able to
/// consolidate mutiple types of errors from multiple sources into a single,
/// consistent error type.
/// 
/// # Example imports
/// ```
/// use lemon_bugsnag_rs::common::error::{
///     Error,
///     ErrorStack
/// };
/// ```
pub mod error;
/// Contains various shared traits for clients and builders.
/// # Example imports
/// ```
/// use lemon_bugsnag_rs::common::traits::{
///     backend_builder_trait_sync,
///     backend_builder_trait_async,
///     client_trait_sync,
///     client_trait_async,
///     decider_trait_sync,
///     decider_trait_async,
/// };
/// ```
pub mod traits;
