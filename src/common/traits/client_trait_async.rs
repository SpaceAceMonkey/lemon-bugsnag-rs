/// Trait to be implemented for asynchronous backend clients. For example, a
/// client based on the async_impl components in Reqwest. See
/// [ReqwestErrorAsync](crate::error::reqwest::client::non_blocking::ReqwestErrorAsync).
/// 
/// # Example
/// ```
/// use lemon_bugsnag_rs::common::traits::client_trait_async::ClientTraitAsync;
/// use lemon_bugsnag_rs::common::error::Error;
/// 
/// struct MyAsyncClient {}
/// struct MyAsyncResponse {}
/// 
/// #[async_trait::async_trait]
/// impl ClientTraitAsync for MyAsyncClient {
///     type Response = MyAsyncResponse;
///     type Error = Error;
/// 
///     async fn send(&mut self) -> Result<Self::Response, Self::Error> {
///         // For purposes of this example, BackendClient::send() is a
///         // function that returns Result<MyAsyncResponse, BackendError>,
///         // where From<BackendError> has been implemented for Self::Error.
///         # #[cfg(norun)]
///         let result = BackendClient::send();
///         # let result: Result<Self::Response, Self::Error> = Ok(MyAsyncResponse {});
///         Ok(result?)
///     }
/// }
/// ```
#[async_trait::async_trait]
pub trait ClientTraitAsync
{
    /// The response type returned by the backend client.
    /// ```
    /// use lemon_bugsnag_rs::common::traits::client_trait_async::ClientTraitAsync;
    /// 
    /// struct MyClient {}
    /// # #[cfg(feature = "ureq")]
    /// # {
    /// use ureq::Response;
    /// # #[cfg(norun)]
    /// impl ClientTraitAsync for MyClient {
    ///     type Response = Response;
    /// #    type Error = lemon_bugsnag_rs::common::error::Error;
    /// 
    ///     // ... implement send()
    /// }
    /// # }
    /// ```
    type Response;
    /// The error type to be returned from the `send()` function. In almost all
    /// cases, this should be [crate::common::error::Error], where
    /// `common::error::Error` implements `From<>` for the error type returned 
    /// by your networking library. This ensures a consistent
    /// experience for users of `lemon-bugsnag-rs`. See the `From<>`
    /// implementations in [Error](crate::common::error::Error#trait-implementations)
    /// for examples of this being done with the Ureq and Reqwest networking
    /// libraries.
    type Error: std::error::Error;

    /// Send the client's payload. Relies on the `async_trait` crate for both
    /// declaration and implementation. See
    ///     [the asynchronous Reqwest client](crate::error::reqwest::client::non_blocking::ReqwestErrorAsync)
    /// for an example implementation.
    /// 
    /// # Example
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::common::traits::client_trait_async::ClientTraitAsync;
    /// use lemon_bugsnag_rs::common::traits::backend_builder_trait_async::BackendBuilderTraitAsync;
    /// use lemon_bugsnag_rs::common::traits::decider_trait_async::DeciderTraitAsync;
    /// 
    /// # #[cfg(feature = "async")]
    /// # tokio::runtime::Builder::new_current_thread()
    /// # .enable_all()
    /// # .build()
    /// # .expect("Failed to build current-thread runtime")
    /// # .block_on(async {
    /// let mut cb = ClientBuilder::error();
    /// 
    /// cb.configure(
    ///     std::env::var(
    ///       "NAB_BUGSNAG_RS_API_KEY"
    ///     ).unwrap().as_str()
    ///     , "NAB BugSnag RS Doctest Error Class"
    ///     , "Some geeric error message"
    ///     , "NAB BugSnag RS Doctest Notifier"
    ///     , "0.0.2"
    ///     , "Fake App Stage"
    ///     , "Fake Release Stage"
    /// );
    ///
    /// # #[cfg(doctest_send)]
    /// cb.reqwest().non_blocking().build().unwrap().send().await;
    /// # });
    /// ```
    async fn send(&mut self) -> Result<Self::Response, Self::Error>;
}
