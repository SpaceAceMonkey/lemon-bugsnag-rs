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
/// struct MyAsyncSessionClientBuilder {}
/// struct MySessionClient {}
/// The error has to implement std:error::Error trait
/// struct MyError {}
/// 
/// impl BackendBuilderTrait<MySessionClient, MyError> for MyAsyncSessionClientBuilder {
///     fn build(self) -> Result<MySessionClient, MyError> {
///         Result<MySessionClient, MyError>
///     }
/// }
/// ```
pub trait BackendBuilderTrait<T, E>
where
    E: std::error::Error
{
    /// Returns T on success, E on error, where T is a fully configured and
    /// functional client ready to send its payload.
    ///
    /// # Example
    /// ```
    /// use lemon_bugsnag_rs::error::reqwest::builder::blocking::{
    ///     ClientBuilderReqwestErrorSync
    /// };
    /// use lemon_bugsnag_rs::common::traits::backend_builder::BackendBuilderTrait;
    /// use lemon_bugsnag_rs::session::ureq::client::blocking::UreqSessionSync;
    /// use lemon_bugsnag_rs::common::error::ErrorStack;
    /// 
    /// impl BackendBuilderTrait <UreqSessionSync, ErrorStack> for ClientBuilderReqwestErrorSync {
    ///     fn build() -> Result <UreqSessionSync, ErrorStack> {
    ///       // ... 
    ///     }
    /// }
    /// ```
    fn build(self) -> Result<T, E>;
}
