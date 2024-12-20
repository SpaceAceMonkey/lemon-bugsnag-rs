/// Contains the fields that are submitted to the BugSnag API as part of the
/// error reporting payload.
/// 
/// ```
/// // Only available from within this crate and not intended to be created
/// // by the users of the library.
/// #[cfg(norun)]
/// use lemon_bugsnag_rs::error::payload::Payload;
/// ```
pub mod payload;
#[cfg(feature = "reqwest")]
pub mod reqwest;
#[cfg(feature = "ureq")]
pub mod ureq;
/// Contains structs and impls for communicating with the BugSnag
/// error-reporting API.
/// 
/// ```
/// use lemon_bugsnag_rs::error::error_client_builder::ErrorClientBuilder;
/// ```
pub mod error_client_builder;