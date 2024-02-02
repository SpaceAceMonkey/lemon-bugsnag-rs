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
                self.client_builder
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
