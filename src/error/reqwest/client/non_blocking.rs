use reqwest::{Client, Response};
use url::Url;

use crate::{common::{error::Error, traits::client_trait_async::ClientTraitAsync}, error::payload::Payload};


#[derive(Debug)]
/// Asynchronous Reqwest client for the BugSnag error API.
/// 
/// ```
/// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
/// use lemon_bugsnag_rs::common::traits::decider_trait_async::DeciderTraitAsync;
/// use lemon_bugsnag_rs::common::traits::backend_builder_trait_async::BackendBuilderTraitAsync;
///
/// let mut error_builder = ClientBuilder::error();
///
/// let configured_builder = error_builder.configure(
///     "Fake API Key",
///     "Doctest configure example error class",
///     "It's not really an error, per se...",
///     "ErrorClientBuilder documentation test notifier",
///     "1.0.0",
///     "Doctest app type",
///     "Production, of course"
/// );
/// 
/// // Retrieve a ReqwestErrorAsync.
/// let client = configured_builder.reqwest().non_blocking().build().unwrap();
/// ```
pub struct ReqwestErrorAsync {
    /// The API endpoint URL
    pub url: Url,
    /// A Non blocking Reqwest client
    pub client: Client,
    pub (crate) payload: Payload
}

#[async_trait::async_trait]
impl ClientTraitAsync for ReqwestErrorAsync {
    type Response = Response;
    type Error = Error;

/// Sends the asychronous request to Bugsnag's Error Reporting API using the 
/// reqwest client
/// 
/// ```
/// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
/// use lemon_bugsnag_rs::common::traits::decider_trait_async::DeciderTraitAsync;
/// use lemon_bugsnag_rs::common::traits::client_trait_async::ClientTraitAsync;
/// use lemon_bugsnag_rs::common::traits::backend_builder_trait_async::BackendBuilderTraitAsync;
///
/// # #[cfg(feature = "async")]
/// # tokio::runtime::Builder::new_current_thread()
/// # .enable_all()
/// # .build()
/// # .expect("Failed to build current-thread runtime")
/// # .block_on(async {
/// let mut error_builder = ClientBuilder::error();
///
/// let configured_builder = error_builder.configure(
///     "Fake API Key",
///     "Doctest configure example error class",
///     "It's not really an error, per se...",
///     "ErrorClientBuilder documentation test notifier",
///     "1.0.0",
///     "Doctest app type",
///     "Production, of course"
/// );
/// 
/// // Retrieve a ReqwestErrorAsync.
/// let client = configured_builder.reqwest().non_blocking().build().unwrap();
/// # #[cfg(feature = "norun")]
/// let response = client.send().await;
/// # });
/// ```
    async fn send(&mut self) -> Result<Self::Response, Self::Error> {
        Ok(
            self.client.post(self.url.clone())
                .json(&self.payload).send().await?
        )
    }
}

