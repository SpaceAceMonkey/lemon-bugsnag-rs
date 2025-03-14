use chrono::Timelike;
use reqwest::blocking::Client;
use url::Url;

use crate::{
    common::{error::Error, traits::client_trait_sync::ClientTraitSync},
    session::payload::Payload,
};

/// Synchronous Reqwest client for the BugSnag Session API.
///
/// ```
/// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
/// use lemon_bugsnag_rs::common::traits::decider_trait_sync::DeciderTraitSync;
/// use lemon_bugsnag_rs::common::traits::backend_builder_trait_sync::{
///     BackendBuilderTraitSync
/// };
///
/// let mut session_client_builder = ClientBuilder::session();
///
/// let configured_builder = session_client_builder.configure(
///     "Fake API Key",
///     "Fake Notifier",
///     "1.3.2",
///     "Production",
///     "1.0.0"
/// );
///
/// let built_client = configured_builder.reqwest().blocking().build();
/// assert!(built_client.is_ok());
///
/// // Retrieve a ReqwestErrorSync.
/// let sync_client = built_client.unwrap();
/// ```
pub struct ReqwestSessionSync {
    /// The API endpiont URL.
    pub url: Url,
    ///  A blocking Reqwest client.
    pub client: Client,
    pub(crate) payload: Payload,
}

impl ClientTraitSync for ReqwestSessionSync {
    type Response = reqwest::blocking::Response;
    type Error = Error;

    /// Send the payload to the BugSnag Session API.
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::common::traits::decider_trait_sync::DeciderTraitSync;
    /// use lemon_bugsnag_rs::common::traits::backend_builder_trait_sync::{
    ///     BackendBuilderTraitSync
    /// };
    ///
    /// let mut session_client_builder = ClientBuilder::session();
    ///
    /// let configured_builder = session_client_builder.configure(
    ///     "Fake API Key",
    ///     "Fake Notifier",
    ///     "1.3.2",
    ///     "Production",
    ///     "1.0.0"
    /// );
    ///
    /// let client = configured_builder.reqwest().blocking().build().unwrap();
    ///
    /// # #[cfg(norun)]
    /// client.send();
    /// ```
    fn send(&mut self) -> Result<Self::Response, Self::Error> {
        let mut time = chrono::Utc::now();
        time = time.with_second(0).unwrap_or(time);
        time = time.with_nanosecond(0).unwrap_or(time);

        let mut request_builder = self.client.post(self.url.clone());
        request_builder = request_builder.header(
            "Bugsnag-Sent-At",
            time.to_rfc3339_opts(chrono::SecondsFormat::Millis, true),
        );

        Ok(request_builder.json(&self.payload).send()?)
    }
}
