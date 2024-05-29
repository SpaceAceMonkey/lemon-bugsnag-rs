use crate::common::traits::sync_decider::{SyncDeciderInternal, SyncDeciderTrait};
use super::{blocking::ClientBuilderReqwestErrorSync, non_blocking::ClientBuilderReqwestErrorAsync};
use reqwest::{blocking::ClientBuilder as ReqwestBlockingClientBuilder, ClientBuilder as ReqwestClientBuilder};

#[cfg(feature = "reqwest")]
pub struct ReqwestErrorDecider {
    pub(crate) internal: SyncDeciderInternal
}

#[cfg(feature = "reqwest")]
impl SyncDeciderTrait<ClientBuilderReqwestErrorAsync, ClientBuilderReqwestErrorSync>
    for ReqwestErrorDecider
{
    #[cfg(feature = "sync")]
    fn blocking(self) -> ClientBuilderReqwestErrorSync {
        ClientBuilderReqwestErrorSync {
            client_builder: ReqwestBlockingClientBuilder::default(),
            options: self.internal.builder.options.clone(),
            api_key: self.internal.builder.api_key.clone(),
            payload_version: self.internal.builder.payload_version_override.clone().unwrap_or(
                self.internal.builder.payload_version.clone()
            ),
            notifier: self.internal.builder.notifier.clone(),
            events: self.internal.builder.events.clone()
        }
    }

    #[cfg(feature = "async")]
    fn non_blocking(self) -> ClientBuilderReqwestErrorAsync {
        ClientBuilderReqwestErrorAsync {
            client_builder: ReqwestClientBuilder::default(),
            options: self.internal.builder.options.clone(),
            api_key: self.internal.builder.api_key.clone(),
            payload_version: self.internal.builder.payload_version_override.clone().unwrap_or(
                self.internal.builder.payload_version.clone()
            ),
            notifier: self.internal.builder.notifier,
            events: self.internal.builder.events,
        }
    }
}