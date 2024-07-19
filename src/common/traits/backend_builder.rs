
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
    E: std::error::Error
{
    fn build(self) -> Result<T, E>;
}
