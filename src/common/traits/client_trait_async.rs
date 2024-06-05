use super::client_trait::ClientTrait;

/// Trait to be implemented for asynchronous backend clients. For example, a
/// client based on the async_impl components in Reqwest.
#[async_trait::async_trait]
pub trait ClientTraitAsync<T, E> : ClientTrait
    where E: std::error::Error
{
    async fn send(&mut self) -> Result<T, E>;
}