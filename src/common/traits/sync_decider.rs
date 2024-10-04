/// Trait to implement on client builders that provide both synchronous
/// and asynchronous clients.
/// 
/// This trait provides the blocking() and non_blocking()
/// interface for selecting which sort of networking
/// client to create and return to the caller.
pub trait SyncDeciderTrait<A, S>
{
    #[cfg(feature = "async")]
    /// Returns A where A is an asynchronous client. See [ReqwestErrorDecider::non_blocking()](crate::error::reqwest::builder::decider::ReqwestErrorDecider::non_blocking()).
    fn non_blocking(self) -> A;
    #[cfg(feature = "sync")]
    /// Returns S where S is a synchronous client. See [ReqwestErrorDecider::blocking()](crate::error::reqwest::builder::decider::ReqwestErrorDecider::blocking()).
    fn blocking(self) -> S;
}