/// Common options and settings that will be used no matter which back end
/// networking library is chosen.
pub(crate) mod builder_options;
/// Client builder for generating API-specific clients. Also contains the
/// internal client builder used to configure common options.
/// # Example import
/// ```
/// use lemon_bugsnag_rs::common::builder::client_builder::{
///     ClientBuilder
/// };
/// ```
pub mod client_builder;

/// Structs and Enums for error handling.
/// # Example import
/// ```
/// use lemon_bugsnag_rs::common::builder::error::{
///   BuilderError
/// };
/// ```
pub mod error;
