use super::blocking::ClientBuilderReqwestSessionSync;
use super::non_blocking::ClientBuilderReqwestSessionAsync;
use crate::common::traits::sync_decider::SyncDeciderTrait;
use crate::session::session_client_builder_internal::SessionClientBuilderInternal;
use reqwest::blocking::ClientBuilder as BlockingClientBuilder;
use reqwest::ClientBuilder as NonBlockingClientBuilder;

pub struct ReqwestSessionDecider {
    pub(crate) builder: SessionClientBuilderInternal,
}

impl SyncDeciderTrait<ClientBuilderReqwestSessionAsync, ClientBuilderReqwestSessionSync>
    for ReqwestSessionDecider
{
    #[cfg(feature = "sync")]
    fn blocking(self) -> ClientBuilderReqwestSessionSync {
        ClientBuilderReqwestSessionSync {
            client_builder: BlockingClientBuilder::default(),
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
                |session_counts|
            {
                Some(session_counts.values().cloned().collect())
            }),
        }
    }

    #[cfg(feature = "async")]
    fn non_blocking(self) -> ClientBuilderReqwestSessionAsync {
        ClientBuilderReqwestSessionAsync {
            client_builder: NonBlockingClientBuilder::default(),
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
                |session_counts|
            {
                Some(session_counts.values().cloned().collect())
            }),
        }
    }
}
