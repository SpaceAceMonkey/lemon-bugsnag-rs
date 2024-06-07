use crate::{common::traits::sync_decider::SyncDeciderTrait, error::error_client_builder_internal::ErrorClientBuilderInternal};
use super::{blocking::ClientBuilderReqwestErrorSync, non_blocking::ClientBuilderReqwestErrorAsync};
use reqwest::{blocking::ClientBuilder as ReqwestBlockingClientBuilder, ClientBuilder as ReqwestClientBuilder};

pub struct ReqwestErrorDecider {
    pub(crate) builder: ErrorClientBuilderInternal
}

impl SyncDeciderTrait<ClientBuilderReqwestErrorAsync, ClientBuilderReqwestErrorSync>
    for ReqwestErrorDecider
{
    #[cfg(feature = "sync")]
    fn blocking(self) -> ClientBuilderReqwestErrorSync {
        ClientBuilderReqwestErrorSync {
            client_builder: ReqwestBlockingClientBuilder::default(),
            options: self.builder.options.clone(),
            api_key: self.builder.api_key.clone(),
            payload_version: self.builder.payload_version_override.clone().unwrap_or(
                self.builder.payload_version.clone()
            ),
            notifier: self.builder.notifier.clone(),
            events: self.builder.events.clone()
        }
    }

    #[cfg(feature = "async")]
    fn non_blocking(self) -> ClientBuilderReqwestErrorAsync {
        ClientBuilderReqwestErrorAsync {
            client_builder: ReqwestClientBuilder::default(),
            options: self.builder.options.clone(),
            api_key: self.builder.api_key.clone(),
            payload_version: self.builder.payload_version_override.clone().unwrap_or(
                self.builder.payload_version.clone()
            ),
            notifier: self.builder.notifier,
            events: self.builder.events,
        }
    }
}