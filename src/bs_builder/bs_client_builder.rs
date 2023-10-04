use std::collections::HashMap;
use reqwest::Url;

use crate::bs_client::bs_client_type::BsClientType;

use super::{bs_client_builder_internal::{BsClientBuilderInternal, BsClientErrorBuilderInternal}, bs_client_builder_options::BsClientBuilderOptions, bs_client_builder_reqwest_error::BsClientBuilderReqwestError};

pub struct BsClientBuilder;

impl BsClientBuilder {
    pub fn error() -> BsClientErrorBuilderInternal {
        let mut headers: HashMap<String, String> = HashMap::new();
        headers.insert("Bugsnag-Payload-Version".into(), "5".into());

        BsClientErrorBuilderInternal {
            builder_internal: BsClientBuilderInternal {
                options: BsClientBuilderOptions {
                    // ToDo: Make sure this is private as far as the user is
                    // concerned, so they cannot create this struct on their
                    // own.
                    client_type: BsClientType::Error,
                    scheme: None,
                    url: Some(Url::parse("https://notify.bugsnag.com/").unwrap()),
                    host: None,
                    port: None,
                    endpoint: None,
                    api_key: None,
                    // Note: In any future clients, headers needs to always be
                    // initialized. A simple HashMap::new() is sufficient.
                    headers: Some(headers)
                }
            }
        }
    }

    // pub fn session(self) -> BsClientBuilderInternal {
    //     let mut headers: HashMap<String, String> = HashMap::new();
    //     headers.insert("Bugsnag-Payload-Version".into(), "1.0".into());

    //     BsClientBuilderInternal {
    //         options: BsClientBuilderOptions {
    //             client_type: BsClientType::Session,
    //             scheme: None,
    //             url: Some(Url::parse("https://sessions.bugsnag.com/").unwrap()),
    //             host: None,
    //             port: None,
    //             endpoint: None,
    //             api_key: None,
    //             headers: Some(headers)
    //         }
    //     }
    // }
}



