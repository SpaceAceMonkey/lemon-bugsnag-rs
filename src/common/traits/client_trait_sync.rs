use super::client_trait::ClientTrait;

/// Trait to be implemented for synchronous backend clients. For example, a
/// client built using [ureq::Request] as the backend. See
/// [UreqErrorSync](crate::error::ureq::client::blocking::UreqErrorSync).
pub trait ClientTraitSync<T, E> : ClientTrait
    where E: std::error::Error
{
    /// Send the client's payload.
    fn send(&mut self) -> Result<T, E>;
}