use std::{rc::Rc, cell::RefCell, borrow::BorrowMut};

use reqwest::{ClientBuilder, header::{HeaderValue, HeaderMap, HeaderName}, Client, Error};

use crate::{bs_client::{bs_client_trait::BsClientTrait, bs_client_reqwest_error::BsClientReqwestError}, bs_event::{bs_notifier::BsNotifier, bs_event_error::BsEventError}};

use super::{bs_backend_builder_trait::BsBackendBuilderTrait, bs_client_builder_options::BsClientBuilderOptions};

pub struct BsClientBuilderReqwestError {
    pub client_builder: ClientBuilder,
    pub options: BsClientBuilderOptions,
    pub api_key: Option<String>,
    pub payload_version: String,
    pub notifier: Option<BsNotifier>,
    pub events: Option<Vec<BsEventError>>
}

impl BsClientBuilderReqwestError {
    pub fn client_builder(&mut self, client_builder: ClientBuilder) {
        self.client_builder = client_builder;
    }
}

impl BsBackendBuilderTrait<BsClientReqwestError, Error> for BsClientBuilderReqwestError {
    fn build(mut self) -> 
        Result<BsClientReqwestError, Error> {
        let url = Self::cobble(&mut self.options);

        let mut payload = crate::bs_event::bs_payload_error
            ::BsPayloadError::default();

        if self.api_key.is_some() {
            let headers = self.options.headers.as_mut().unwrap();
            headers.insert(
                "Bugsnag-Api-Key".to_string(),
                self.api_key.clone().unwrap()
            );

            payload.api_key = self.api_key.clone();
        }

        payload.payload_version = self.payload_version.clone();
        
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

        Ok(BsClientReqwestError {
            url,
            client,
            payload
        })
    }
}
