use std::{collections::HashMap, cell::RefCell, rc::Rc};
use reqwest::{Url, ClientBuilder};

use crate::bs_client::bs_client_type::BsClientType;

use super::{bs_client_builder_options::BsClientBuilderOptions, bs_client_builder_reqwest_error::BsClientBuilderReqwestError};

// ToDo: Consider making this internal or private to hide
// it from the end user.
pub struct BsClientBuilderInternal {
    pub(crate) options: BsClientBuilderOptions
}

// ToDo: Do we want to return references, or should we
// return owned values?
impl BsClientBuilderInternal {
    pub fn client_type(&self) -> &BsClientType {
        &self.options.client_type
    }

    pub fn scheme(&self) -> Option<&String> {
        self.options.scheme.as_ref()
    }

    pub fn set_scheme(&mut self, scheme: String) -> &mut Self {
        self.options.scheme = Some(scheme);

        self
    }

    pub fn url(&self) -> Option<&Url> {
        self.options.url.as_ref()
    }

    pub fn set_url(&mut self, url: Url) -> &mut Self {
        self.options.url = Some(url);

        self
    }

    pub fn host(&self) -> Option<&String> {
        self.options.host.as_ref()
    }

    pub fn set_host(&mut self, host: String) -> &mut Self {
        self.options.host = Some(host);

        self
    }

    pub fn port(&self) -> Option<&u16> {
        self.options.port.as_ref()
    }

    pub fn set_port(&mut self, port: u16) -> &mut Self {
        self.options.port = Some(port);

        self
    }

    pub fn endpoint(&self) -> Option<&String> {
        self.options.endpoint.as_ref()
    }

    pub fn set_endpoint(&mut self, endpoint: String) -> &mut Self {
        self.options.endpoint = Some(endpoint);

        self
    }

    // ToDo: Do we want to force the user to specify an API key by,
    // for example, adding another intermediate builder struct,
    // such as BsApiKeyConfigured which would provide the error()
    // and session() methods, or possibly by checking for the
    // existence of the API key in the build() method?
    // Update: No, let the user send without the API key and deal
    // with the fallout. There's only so much we can do to save
    // the user from himself or herself. I made this update on
    // 8/8/2023 while working alone. Remember to talk it over with
    // the other Rusty Rebels.
    pub fn set_api_key(&mut self, key: &str) -> &mut Self {
        self.options.api_key = Some(key.into());

        self
    }

    pub fn api_key(&self) -> Option<&String> {
        self.options.api_key.as_ref()
    }

    pub fn headers(&self) -> Option<&HashMap<String, String>> {
        self.options.headers.as_ref()
    }

    pub fn add_header(&mut self, header_name: String, header_value: String) -> &mut Self {
        // This HashMap should always be initialized, because this struct should
        // only be instantiated using BsClientBuilder. If it is not, that is
        // user error.
        // ToDo: Make this comment less aggressive before pushing to public
        // repository.
        // ToDo: We are forced to clone() the headers HashMap if we use our getter.
        // This is because the getter returns a reference, and we cannot get a
        // mutable handle to something that is behind a & reference. This causes us
        // to have to clone the entire headers HashMap each time we add a header.
        // Do we want to cut the getter out of the equation and simply access
        // options.headers directly here in the setter?
        let mut headers = self.headers().unwrap().clone();
        headers.insert(header_name, header_value);
        self.options.headers = Some(headers);

        self
    }
}

pub struct BsClientErrorBuilderInternal {
    pub builder_internal: BsClientBuilderInternal
}

impl BsClientErrorBuilderInternal {
    pub fn reqwest(self) -> BsClientBuilderReqwestError {
        BsClientBuilderReqwestError {
            client_or_builder: ClientBuilder::default(),
            options: self.builder_internal.options
        }
    }
}
pub struct BsClientSessionBuilderInternal {
    pub builder_internal: BsClientBuilderInternal
}

// impl BsClientSessionBuilderInternal {
//     pub fn reqwest(self) -> BsClientBuilderReqwestSession {
//         BsClientBuilderReqwestSession {
//             client_or_builder: ClientBuilder::default(),
//             options: self.builder_internal.options
//         }
//     }
// }

// pub trait BsClientBuilderInternalTrait {
//     fn reqwest(self) -> ;
// }