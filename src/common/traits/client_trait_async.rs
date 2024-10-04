use super::client_trait::ClientTrait;

/// Trait to be implemented for asynchronous backend clients. For example, a
/// client based on the async_impl components in Reqwest. See
/// [ReqwestErrorAsync](crate::error::reqwest::client::non_blocking::ReqwestErrorAsync).
#[async_trait::async_trait]
pub trait ClientTraitAsync<T, E> : ClientTrait
    where E: std::error::Error
{
    /// Send the client's payload. Relies on the `async_trait` crate for both
    /// declaration and implementation. See [the asynchronous Reqwest client](crate::error::reqwest::client::non_blocking::ReqwestErrorAsync)
    /// for an example implementation.
    async fn send(&mut self) -> Result<T, E>;
}