use chrono::Timelike;
use ureq::{Request, Response};
use url::Url;

use crate::{
    common::{error::Error, traits::client_trait_sync::ClientTraitSync},
    session::payload::Payload,
};

#[derive(Debug)]
/// # Example
/// ```
/// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
///
/// // Get a SessionClientBuilder with default options.
/// let mut cb = ClientBuilder::session();
///
/// // Get a ClientBuilderUreqSessionSync from the SessionClientBuilder.
/// let ub = cb.ureq();
/// ```
pub struct UreqSessionSync {
    /// The UFL of the API endpoint.
    pub url: Url,
    /// The Ureq Request struct that will make the network request.
    pub request: Request,
    pub(crate) payload: Payload,
}

impl ClientTraitSync for UreqSessionSync {
    type Response = Response;
    type Error = Error;

    /// # Example
    /// ```
    /// // This example requires the optional-builders feature
    ///
    /// use lemon_bugsnag_rs::common::{
    ///   traits::{
    ///     client_trait_sync::ClientTraitSync,
    ///     backend_builder_trait_sync::BackendBuilderTraitSync
    ///   }
    ///   , builder::client_builder::ClientBuilder
    /// };
    /// use lemon_bugsnag_rs::session::payload::notifier::Notifier;
    ///
    /// // Get a Session client builder with default options.
    /// let mut cb = ClientBuilder::session();
    ///
    /// // Configure necessary portions of the Session client builder.
    /// cb.set_api_key("DD246822446688DD");
    /// cb.set_notifier(
    ///   Notifier::builder()
    ///   .set_name("Name")
    ///   .set_version("2.0")
    ///   .build()
    ///   .unwrap()
    /// );
    ///
    /// // Get a ClientBuilderUreqSessionSync from the SessionClientBuilder.
    /// let mut ub = cb.ureq();
    ///
    /// // Build the UreqSessionSync client. Note that you could structure your
    /// // code to use the [?](https://doc.rust-lang.org/reference/expressions/operator-expr.html#the-question-mark-operator)
    /// // operator rather than matching on the result of build().
    /// match ub.build() {
    ///   Err(errors) => {
    ///     errors.errors.into_iter().for_each(|error| {
    ///       // Handle builder errors.
    ///       # assert!(false, "{}", error.error());
    ///     })
    ///   },
    ///   Ok(mut client) => {
    ///     // Send the payload.
    ///     match client.send() {
    ///       Err(error) => {
    ///         // Handle Ureq client error.
    ///         # assert!(false, "Error sending UreqSessionSync payload.");
    ///       },
    ///       Ok(response) => {
    ///         // Handle successful response.
    ///       }
    ///     }
    ///   }
    /// }
    /// ```
    fn send(&mut self) -> Result<Self::Response, Self::Error> {
        let mut time = chrono::Utc::now();
        time = time.with_second(0).unwrap_or(time);
        time = time.with_nanosecond(0).unwrap_or(time);

        let request = self
            .request
            .clone()
            .set("Bugsnag-Sent-At", &time.to_string());

        match request.send_json(self.payload.clone()) {
            Ok(resp) => Ok(resp),
            Err(err) => {
                match err {
                    ureq::Error::Status(_, resp) => {
                        Ok(resp)
                    }
                    ureq::Error::Transport(_) => {
                        Err(err.into())
                    },
                }
            },
        }
    }
}
