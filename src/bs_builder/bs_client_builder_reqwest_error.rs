use std::{rc::Rc, cell::RefCell, borrow::BorrowMut};

use reqwest::{ClientBuilder, header::{HeaderValue, HeaderMap, HeaderName}, Client, Error};

use crate::{bs_client::{bs_client_trait::BsClientTrait, bs_client_reqwest_error::BsClientReqwestError}, bs_event::{bs_notifier::BsNotifier, bs_event_error::BsEventError, bs_payload_error::BsPayloadError}, bs_error::{bs_error::{BsError, BsErrorType}, bs_enum_builder_error::BsEnumBuilderError}};

use super::{bs_backend_builder_trait::BsBackendBuilderTrait, bs_client_builder_options::BsClientBuilderOptions, bs_client_builder_reqwest_error_sync::BsClientBuilderReqwestErrorSync};

pub struct BsClientBuilderReqwestError {
    pub client_builder: ClientBuilder,
    pub options: BsClientBuilderOptions,
    pub api_key: Option<String>,
    pub payload_version: String,
    pub notifier: Option<BsNotifier>,
    pub events: Option<Vec<BsEventError>>
}

impl BsClientBuilderReqwestError {
    pub fn set_client_builder(&mut self, client_builder: ClientBuilder) {
        self.client_builder = client_builder;
    }

    pub fn sync(self) -> BsClientBuilderReqwestErrorSync {
        BsClientBuilderReqwestErrorSync {
            client_builder: reqwest::blocking::ClientBuilder::from(self.client_builder),
            options: self.options,
            api_key: self.api_key,
            payload_version: self.payload_version,
            notifier: self.notifier,
            events: self.events,
        }
    }
}

impl BsBackendBuilderTrait<BsClientReqwestError, BsError> for BsClientBuilderReqwestError {
    fn build(mut self) -> 
        Result<BsClientReqwestError, BsError> {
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

            let payload = BsPayloadError {
                api_key: self.api_key,
                payload_version: self.payload_version,
                notifier: self.notifier.unwrap(),
                events: self.events.unwrap(),
            };            

            // ToDo: Clone options? Is there any point given that the client_builder
            // above is getting consumed and there's nothing we can do about that?
            // See 11/14/2023 comments in todo file.
            let url = Self::cobble(self.options)?;

            Ok(BsClientReqwestError {
                url,
                client,
                payload
            })
        } else {
            Err(BsEnumBuilderError::MissingField(missing_fields).into())
        }
    }
}

// impl BsClientBuilderReqwestError {
//     fn configure_client(options: &BsClientBuilderOptions, client_builder: &mut ClientBuilder) {
//         client_builder.
//     }
// }