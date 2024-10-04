use super::client_trait::ClientTrait;


/// Trait to be implemented by builders specific to various backend providers,
/// such as Reqwest and Ureq. See
/// [ClientBuilderReqwestErrorSync](
///     crate::error::reqwest::builder::blocking::ClientBuilderReqwestErrorSync
/// ).
/// [ClientBuilderReqwestErrorAsync](
///     crate::error::reqwest::builder::non_blocking::ClientBuilderReqwestErrorAsync
/// ).
/// [ClientBuilderUreqErrorSync](
///     crate::error::ureq::builder::blocking::ClientBuilderUreqErrorSync
/// )
/// [ClientBuilderReqwestSessionSync](
///     crate::session::reqwest::builder::blocking::ClientBuilderReqwestSessionSync
/// ).
/// [ClientBuilderReqwestSessionAsync](
///     crate::session::reqwest::builder::non_blocking::ClientBuilderReqwestSessionAsync
/// ).
pub trait BackendBuilderTrait<T, E>
where
    T: ClientTrait,
    E: std::error::Error
{
    /// Returns T on success, E on error, where T is intended to be a
    /// fully-functional client ready to send its payload.
    fn build(self) -> Result<T, E>;
}
