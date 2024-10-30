/// Trait to implement on client builders that provide asynchronous clients
/// 
/// This trait provides the non_blocking() interface for selecting which sort of
/// networking client to create and return to the caller. 
/// See [Implementors](#implementors)
/// 
/// # Example
/// ```
/// use lemon_bugsnag_rs::common::traits::builder_trait_async::BuilderTraitAsync;
/// 
///
/// struct MyAsyncClient {}
/// struct MyAsyncBuilder {}
/// impl BuilderTraitAsync for MyAsyncBuilder<MyAsyncClient> {
///   fn non_blocking() -> MyAsyncClient {
///     MyAsyncClient {}
///   }
/// }
/// ```
pub trait BuilderTraitAsync<A>
{
    #[cfg(feature = "async")]
    /// Returns A where A is an asynchronous client. See [ReqwestErrorDecider::non_blocking()](crate::error::reqwest::builder::decider::ReqwestErrorDecider::non_blocking()).
    fn non_blocking(self) -> A;
}