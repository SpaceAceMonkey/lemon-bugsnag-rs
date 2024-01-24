#[cfg(feature = "reqwest")]
use reqwest::{
    header::{HeaderMap, HeaderName, HeaderValue},
    ClientBuilder,
};

use crate::{event::{
    notifier::Notifier, error_payload::{error::Event, Payload},
}, error::{Error, BuilderError}};
use crate::client::{
        builder::builder::{BackendBuilderTrait, BuilderOptions},
    };

#[cfg(all(feature = "reqwest", feature = "async"))]
use crate::client::reqwest_error_async::ReqwestErrorAsync;

#[cfg(all(feature = "reqwest", feature = "sync"))]
use super::error_sync::ClientBuilderReqwestErrorSync;

#[cfg(all(feature = "reqwest", feature = "async"))]
pub struct ClientBuilderReqwestErrorAsync {
    pub client_builder: ClientBuilder,
    pub options: BuilderOptions,
    pub api_key: Option<String>,
    pub payload_version: String,
    pub notifier: Option<Notifier>,
    pub events: Option<Vec<Event>>,
}

#[cfg(all(feature = "reqwest", feature = "async"))]
impl ClientBuilderReqwestErrorAsync {
    pub fn set_client_builder(&mut self, client_builder: ClientBuilder) {
        self.client_builder = client_builder;
    }

    // ToDo: See note about sync and async in error_async.rs.
    // pub fn sync(self) -> ClientBuilderReqwestErrorSync {
    //     ClientBuilderReqwestErrorSync {
    //         client_builder: self.client_builder,
    //         options: self.options,
    //         api_key: self.api_key,
    //         payload_version: self.payload_version,
    //         notifier: self.notifier,
    //         events: self.events,
    //     }
    // }
}

#[cfg(all(feature = "reqwest", feature = "async"))]
impl BackendBuilderTrait<ReqwestErrorAsync, Error> for ClientBuilderReqwestErrorAsync {
    fn build(mut self) -> Result<ReqwestErrorAsync, Error> {
        let mut missing_fields: Vec<String> = Vec::new();

        let headers = self.options.headers.as_mut().unwrap();
        if self.api_key.is_some() {
            headers.insert("Bugsnag-Api-Key".to_string(), self.api_key.clone().unwrap());
        }

        headers.insert(
            "Bugsnag-Payload-Version".into(),
            self.payload_version.clone(),
        );

        // We check the headers and not self.api_key because it is possible for
        // the user to have directly set the API key in the headers, bypassing
        // set_api_key().
        if !headers.contains_key("Bugsnag-Api-Key") {
            missing_fields.push("api_key".into());
        }

        if self.notifier.is_none() {
            missing_fields.push("notifier".into());
        }

        if self.events.is_none() {
            missing_fields.push("events".into());
        }

        // Self::configure_client(&self.options, &mut self.client_builder);
        if missing_fields.len() == 0 {
            let client = self
                .client_builder
                // ToDo: I'm not sure I like relying on headers always being
                // initialized. See comment in error() in
                // bs_client_builder.rs for details. Perhaps we should not
                // assume headers will always be initialized, and rather we
                // should match on it before using it. See also api_key
                // code, above.
                .default_headers(
                    self.options
                        .headers
                        .as_ref()
                        .unwrap()
                        .into_iter()
                        .map(|(header_name, header_value)| {
                            (
                                HeaderName::from_bytes(header_name.as_bytes()).unwrap(),
                                HeaderValue::from_str(&header_value).unwrap(),
                            )
                        })
                        .collect::<HeaderMap>(),
                )
                .build()?;

            let payload = Payload {
                api_key: self.api_key,
                payload_version: self.payload_version,
                notifier: self.notifier.unwrap(),
                events: self.events.unwrap(),
            };

            // ToDo: Clone options? Is there any point given that the client_builder
            // above is getting consumed and there's nothing we can do about that?
            // See 11/14/2023 comments in todo file.
            let url = Self::cobble(self.options)?;

            Ok(ReqwestErrorAsync {
                url,
                client,
                payload,
            })
        } else {
            Err(BuilderError::MissingField(missing_fields).into())
        }
    }
}

// impl ClientBuilderReqwestError {
//     fn configure_client(options: &BuilderOptions, client_builder: &mut ClientBuilder) {
//         client_builder.
//     }
// }
