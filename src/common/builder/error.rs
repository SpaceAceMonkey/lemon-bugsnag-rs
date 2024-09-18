use std::fmt::Display;



/// Enum describing errors that can be returned from struct builders.
/// ```
/// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
/// use lemon_bugsnag_rs::common::traits::sync_decider::SyncDeciderTrait;
/// use lemon_bugsnag_rs::common::traits::backend_builder::BackendBuilderTrait;
/// use lemon_bugsnag_rs::common::error::ErrorType::ClientBuildError;
///
/// let builder = ClientBuilder::error().reqwest().blocking();
/// match builder.build() {
///     Ok(_) => {
///         // The result will not be OK, because you have not configured
///         // all required fields, such as the notifier and events fields.
///     },
///     Err(err) => {
///         match err.error_type {
///             ClientBuildError => {
///                 // Do your error handling & reporting here!
///                 // This will output text showing that the error was
///                 // a MissingField error.
///                 // println!("Error: {}", err);
///             },
///             _ => { 
///                 // There are other error types, but none relevant to
///                 // this example.
///             }
///         }
///     },
/// }
/// ```
#[derive(Debug)]
pub enum BuilderError<'a> {
    /// Returned when one or more required fields are missing from a
    /// builder's configuration when build() is called.
    MissingField(&'a str, Vec<&'a str>),
    /// Returned when the user has configured incompatible options on a builder.
    ConflictingField(&'a str, Vec<&'a str>)
}

impl<'a> Display for BuilderError<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuilderError::MissingField(struct_name, fields) => {
                write!(f, "Struct {} is missing required field(s) {}.", struct_name, fields.join(", "))
            },
            BuilderError::ConflictingField(struct_name, fields) => {
                write!(f, "Struct {} has conflicting fields. You may only specify one of {}.", struct_name, fields.join(", "))
            }
        }
    }
}
