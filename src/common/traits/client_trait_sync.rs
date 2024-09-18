use super::client_trait::ClientTrait;

/// Trait to be implemented for synchronous backend clients. For example, a
/// client built using Reqwest::blocking as the backend.
pub trait ClientTraitSync<T, E> : ClientTrait
    where E: std::error::Error
{
    fn send(&mut self) -> Result<T, E>;
}