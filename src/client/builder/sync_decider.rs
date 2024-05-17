use reqwest::{blocking::ClientBuilder as ReqwestBlockingClientBuilder, ClientBuilder as ReqwestClientBuilder};

use super::{reqwest::{error_async::ClientBuilderReqwestErrorAsync, error_sync::ClientBuilderReqwestErrorSync, session_async::ClientBuilderReqwestSessionAsync}, ErrorClientBuilderInternal};
use crate::client::builder::builder::ClientBuilderInternal;

/// Trait to implement on clients whose networking library
/// supports both synchronous and asynchronous requests.
/// A = Asynchronous client builder
/// S = Synchronous client builder
/// This trait provides the blocking() and non_blocking()
/// interface for selecting which sort of networking
/// client to create and return to the caller.
pub trait SyncDeciderTrait<A, S>
{
    #[cfg(feature = "async")]
    fn non_blocking(self) -> A;
    #[cfg(feature = "sync")]
    fn blocking(self) -> S;
}

pub struct SyncDeciderInternal {
    pub(crate) builder: ErrorClientBuilderInternal
}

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

// TODO: Is ReqwestSessionDecider the correct name?
pub struct ReqwestSessionDecider {
    pub(crate) builder: ClientBuilderInternal
}

impl ReqwestSessionDecider {
    // ClientBuilderReqwestSessionAsync
    #[cfg(feature = "async")]
    fn non_blocking(self) -> ClientBuilderReqwestSessionAsync {
        ClientBuilderReqwestSessionAsync {
            client_builder: ReqwestClientBuilder::default(),
            options: self.builder.options,
            api_key: self.builder.api_key,
            payload_version: self.builder.payload_version,
            notifier: todo!(),
            app: todo!(),
            device: todo!(),
            sessions: todo!(),
            session_count: todo!(),
        }
    }
}