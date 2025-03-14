use crate::session::session_client_builder::SessionClientBuilder;

#[cfg(all(feature = "session-client", feature = "async"))]
use super::non_blocking::ClientBuilderReqwestSessionAsync;
#[cfg(feature = "async")]
use crate::common::traits::decider_trait_async::DeciderTraitAsync;
#[cfg(feature = "async")]
use reqwest::ClientBuilder as ReqwestClientBuilder;

#[cfg(all(feature = "session-client", feature = "sync"))]
use super::blocking::ClientBuilderReqwestSessionSync;
#[cfg(feature = "sync")]
use crate::common::traits::decider_trait_sync::DeciderTraitSync;
#[cfg(feature = "sync")]
use reqwest::blocking::ClientBuilder as ReqwestBlockingClientBuilder;

/// Intermediate struct that implements [DeciderTraitAsync] and
/// [DeciderTraitSync], allowing the user to choose between blocking and
/// non-blocking network clients.
///
/// ```
/// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
/// use lemon_bugsnag_rs::common::traits::decider_trait_sync::DeciderTraitSync;
///
/// let mut cb = ClientBuilder::session();
///
/// cb.configure(
///     "YOUR_BUGSNAG_API_KEY"
///     , "NAB BugSnag RS Doctest Notifier"
///     , "0.0.2"
///     , "dev"
///     , "0.2 alpha"
/// );
///
/// // This section of code is broken into two pieces for demonstration
/// // purposes. You can also chain the calls to retrieve a client.
/// // `cb.reqwest().blocking()`
/// let mut decider = cb.reqwest();
/// let client = decider.blocking();
/// ```
pub struct ReqwestSessionDecider {
    pub(crate) builder: SessionClientBuilder,
}

#[cfg_attr(docsrs, doc(cfg(feature = "async")))]
#[cfg(feature = "async")]
impl DeciderTraitAsync<ClientBuilderReqwestSessionAsync>
    for ReqwestSessionDecider
{
    fn non_blocking(self) -> ClientBuilderReqwestSessionAsync {
        ClientBuilderReqwestSessionAsync {
            client_builder: ReqwestClientBuilder::default(),
            options: self.builder.options.clone(),
            api_key: self.builder.api_key.clone(),
            payload_version: self
                .builder
                .payload_version_override
                .clone()
                .unwrap_or(self.builder.payload_version.clone()),
            notifier: self.builder.notifier.clone(),
            app: self.builder.app.clone(),
            device: self.builder.device.clone(),
            sessions: self.builder.sessions.clone(),
            session_counts: self.builder.session_counts.and_then(
                |session_counts| {
                    Some(session_counts.values().cloned().collect())
                },
            ),
        }
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "sync")))]
#[cfg(feature = "sync")]
impl DeciderTraitSync<ClientBuilderReqwestSessionSync>
    for ReqwestSessionDecider
{
    fn blocking(self) -> ClientBuilderReqwestSessionSync {
        ClientBuilderReqwestSessionSync {
            client_builder: ReqwestBlockingClientBuilder::default(),
            options: self.builder.options.clone(),
            api_key: self.builder.api_key.clone(),
            payload_version: self
                .builder
                .payload_version_override
                .clone()
                .unwrap_or(self.builder.payload_version.clone()),
            notifier: self.builder.notifier.clone(),
            app: self.builder.app.clone(),
            device: self.builder.device.clone(),
            sessions: self.builder.sessions.clone(),
            session_counts: self.builder.session_counts.and_then(
                |session_counts| {
                    Some(session_counts.values().cloned().collect())
                },
            ),
        }
    }
}
