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
/// 
/// # Example
/// ```
/// 
/// ```
pub trait BackendBuilderTrait<T, E>
where
    E: std::error::Error
{
    /// Returns T on success, E on error, where T is intended to be a
    /// fully-functional client ready to send its payload.
    ///
    /// # Example
    /// ```
    /// use lemon_bugsnag_rs::error::reqwest::builder::blocking::{
    ///     ClientBuilderReqwestErrorSync
    /// }
    /// impl BackendBuilderTrait <ReqwestErrorSync, Error> for ClientBuilderReqwestErrorSync {
    ///     fn build() -> Result <> {}
    /// 
    /// }
    /// ```
    fn build(self) -> Result<T, E>;
}
