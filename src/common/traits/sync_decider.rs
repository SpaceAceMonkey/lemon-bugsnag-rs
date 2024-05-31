use crate::{common::builder::client_builder_internal::ClientBuilderInternal, error::error_client_builder_internal::ErrorClientBuilderInternal};
use crate::session::reqwest::builder::non_blocking::ClientBuilderReqwestSessionAsync;
use reqwest::ClientBuilder as ReqwestClientBuilder;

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