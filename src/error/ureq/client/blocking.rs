use ureq::{Error as UreqError, Request, Response};
use url::Url;

use crate::{common::{error::Error, traits::client_trait_sync::ClientTraitSync}, error::payload::Payload};


/// Enum describing errors that can be returned from struct builders.
#[derive(Debug)]
pub struct UreqErrorSync {
    pub url: Url,
    pub request: Request,
    pub (crate) payload: Payload
}

impl ClientTraitSync for UreqErrorSync {
    type Response = Response;
    type Error = Error;
    
    /// Sends your request to Ureq's backend
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::common::traits::backend_builder_trait_sync::BackendBuilderTraitSync;
    /// use lemon_bugsnag_rs::common::traits::client_trait_sync::ClientTraitSync;
    /// use lemon_bugsnag_rs::error::payload::Notifier;
    /// 
    /// let mut builder = ClientBuilder::error();
    /// // Use the configure() function to easily configure the client with
    /// // all necessary data.
    /// builder.configure(
    ///   "fake API key"
    ///   , "Error class for grouping errors"
    ///   , "Error message describing error"
    ///   , "Notifier name"
    ///   , "Notifier version"
    ///   , "Node, or Rails, or possibly Android, or maybe something else"
    ///   , "Production, where all the best errors happen"
    /// );
    /// 
    /// // Select Ureq as the networking backend, and build the client.
    /// match builder.ureq().build() {
    ///     Ok(mut client) => {
    ///         match client.send() {
    ///             Ok(res) => {
    ///                 // Do something with the response fetched by the client
    ///             },
    ///             Err(error) => {
    ///                 // Handle errors here due to failure of client sending
    ///                 // your request
    ///                 # assert!(false, "{}", error);
    ///             }
    ///         }
    ///     },
    ///     Err(error) => {
    ///         // Handle your errors here due to failure of your client being built
    ///         # assert!(false, "{}", error.error());
    ///     },
    /// }
    /// ```
    fn send(&mut self) -> Result<Self::Response, Self::Error> {
        match self.request.clone().send_json(self.payload.clone()) {
            Ok(response) => Ok(response),
            Err(err) => {
                match err {
                    UreqError::Status(_, response) => {
                        Ok(response)
                    },
                    UreqError::Transport(_) => {
                        Err(err.into())
                    }
                }
            },
        }
    }
}