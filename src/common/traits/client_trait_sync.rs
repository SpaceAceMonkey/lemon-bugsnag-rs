/// Trait to be implemented for synchronous backend clients. For example, a
/// client built using [ureq::Request] as the backend. See
/// [UreqErrorSync](crate::error::ureq::client::blocking::UreqErrorSync).
/// See [Implementors](ClientTraitSync#implementors)
/// 
/// # Example
/// ```
/// use lemon_bugsnag_rs::common::traits::client_trait_sync::ClientTraitSync;
/// use lemon_bugsnag_rs::common::error::Error;
/// 
/// struct MySyncClient {}
/// struct MySyncResponse {}
/// 
/// impl ClientTraitSync for MySyncClient {
///     type Response = MySyncResponse;
///     type Error = Error;
/// 
///     fn send(&mut self) -> Result<Self::Response, Self::Error> {
///         // For purposes of this example, BackendClient::send() is a
///         // function that returns Result<MySyncResponse, BackendError>,
///         // where From<BackendError> has been implemented for Self::Error.
///         # #[cfg(norun)]
///         let result = BackendClient::send();
///         # let result: Result<Self::Response, Self::Error> = Ok(MySyncResponse {});
///         Ok(result?)
///     }
/// }
/// ```
pub trait ClientTraitSync
{
    /// The response type returned by the backend client.
    type Response;
    /// The error type to be returned from the `send()` function. In almost all
    /// cases, this should be [crate::common::error::Error](crate::common::error::Error),
    /// where `common::error::Error` implements `From<>` for the error type
    /// returned by your networking library. This ensures a consistent
    /// experience for users of `lemon-bugsnag-rs`. See the `From<>`
    /// implementations in [Error](crate::common::error::Error#trait-implementations)
    /// for examples of this being done with the Ureq and Reqwest networking
    /// libraries.
    type Error: std::error::Error;

    /// Send the client's payload.
    /// 
    fn send(&mut self) -> Result<Self::Response, Self::Error>;
}