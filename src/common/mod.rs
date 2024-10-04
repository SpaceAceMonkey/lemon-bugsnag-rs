/// This module exports structs and traits that are shared by Error and Session
/// clients.
pub mod builder;
/// Structs and Enums common to multiple types of client.
pub mod client;
pub(crate) mod cobbler;
/// Structs and code related to error-handling, with a focus on being able to
/// consolidate mutiple types of errors from multiple sources into a single,
/// consistent error type.
pub mod error;
/// Contains various shared traits for clients and builders.
pub mod traits;
