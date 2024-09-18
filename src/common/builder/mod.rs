/// Common options and settings that will be used no matter which back end
/// networking library is chosen.
pub mod builder_options;
/// Client builder for generating API-specific clients. Also contains the
/// internal client builder used to configure common options.
pub mod client_builder;
/// Structs and Enums for error handling.
pub mod error;