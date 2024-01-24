#[cfg(feature = "reqwest")]
use reqwest::header::{HeaderName, HeaderValue, HeaderMap};
#[cfg(all(feature = "reqwest", feature = "async"))]
use reqwest::{ClientBuilder};
#[cfg(all(feature = "reqwest", feature = "sync"))]
use reqwest::{blocking::ClientBuilder as ClientBuilderSync};
#[cfg(all(feature = "reqwest", feature = "async"))]
use crate::client::reqwest_error_sync::ReqwestErrorSync;
#[cfg(all(feature = "reqwest", feature = "async"))]
use super::error_async::ClientBuilderReqwestErrorAsync;
use crate::{event::{notifier::Notifier, error_payload::{error::Event, Payload}}, error::{Error, BuilderError}, client::{builder::builder::{BuilderOptions, BackendBuilderTrait}}};


#[cfg(all(feature = "reqwest", feature = "async"))]
pub struct ClientBuilderReqwestErrorSync {
    pub client_builder: ClientBuilderSync,
    pub(crate) options: BuilderOptions,
    pub(crate) api_key: Option<String>,
    pub(crate) payload_version: String,
    pub(crate) notifier: Option<Notifier>,
    pub(crate) events: Option<Vec<Event>>
}

#[cfg(all(feature = "reqwest", feature = "sync"))]
impl ClientBuilderReqwestErrorSync {
    pub fn set_client_builder(&mut self, client_builder: ClientBuilderSync) {
        self.client_builder = client_builder;
    }

    // ToDo:
    // Previously, we had structured the code so that in order to get the
    // synchronous client, you had to go through the asynchronous client.
    // For example, ClientBuilder::error()::reqwest().sync(). Now that we
    // are changing the structure of the code so that you use
    // ClientBuilder::error()::reqwest()::async() or ::sync(), does this
    // still serve a purpose? Is there a scenario where we need to allow
    // the caller to switch back and forth between synchronous and
    // asynchronous clients? Will they ever have a situation where they
    // don't know if a reactor is running until the last second, or
    // experience some sort of network error that would dictate a
    // last-second change from one to the other?
    // #[cfg(feature = "async")]
    // pub fn non_blocking(self) -> ClientBuilderReqwestErrorAsync {
    //     ClientBuilderReqwestErrorAsync {
    //         client_builder: reqwest::ClientBuilder::from(self.client_builder),
    //         options: self.options,
    //         api_key: self.api_key,
    //         payload_version: self.payload_version,
    //         notifier: self.notifier,
    //         events: self.events,
    //     }
    // }
}

#[cfg(all(feature = "reqwest", feature = "sync"))]
impl BackendBuilderTrait<ReqwestErrorSync, Error> for ClientBuilderReqwestErrorSync {
    fn build(mut self) -> 
        Result<ReqwestErrorSync, Error>
    {
        let mut missing_fields: Vec<String> = Vec::new();

        let headers = self.options.headers.as_mut().unwrap();
        if self.api_key.is_some() {
            headers.insert(
                "Bugsnag-Api-Key".to_string(),
                self.api_key.clone().unwrap()
            );
        }

        headers.insert("Bugsnag-Payload-Version".into(), self.payload_version.clone());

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
            let client =
                ClientBuilderSync::from(self.client_builder)
                // ToDo: I'm not sure I like relying on headers always being
                // initialized. See comment in error() in
                // bs_client_builder.rs for details. Perhaps we should not
                // assume headers will always be initialized, and rather we
                // should match on it before using it. See also api_key
                // code, above.
                .default_headers(self.options.headers.as_ref().unwrap().into_iter().map(
                    |(header_name, header_value)| {
                        (
                            HeaderName::from_bytes(
                                header_name.as_bytes()
                            ).unwrap(),
                            HeaderValue::from_str(&header_value).unwrap()
                        )
                    }
                ).collect::<HeaderMap>())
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

            Ok(ReqwestErrorSync {
                url,
                client,
                payload
            })
        } else {
            Err(BuilderError::MissingField(missing_fields).into())
        }
    }
}
