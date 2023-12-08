use std::{collections::HashMap, cell::RefCell, rc::Rc, hash::Hash, ops::{Deref, DerefMut}};
use reqwest::{Url, ClientBuilder as ReqwestClientBuilder, blocking::ClientBuilder as ReqwestClientBuilderSync};

use crate::{bs_client::bs_client_type::BsClientType, bs_event::{bs_notifier::BsNotifier, bs_event_error::BsEventError}};

use super::{bs_client_builder_options::BsClientBuilderOptions, bs_client_builder_reqwest_error::BsClientBuilderReqwestError};

// ToDo: Consider making this internal or private to hide
// it from the end user.
pub struct BsClientBuilderInternal {
    pub(crate) options: BsClientBuilderOptions,
    pub(crate) api_key: Option<String>,
    pub(crate) payload_version: String,
    pub(crate) payload_version_override: Option<String>,
    pub(crate) notifier: Option<BsNotifier>,
    pub(crate) events: Option<Vec<BsEventError>>
}

// ToDo: Do we want to return references, or should we
// return owned values?
impl BsClientBuilderInternal {
    // ToDo: Support multiple verbs, such as POST, PATCH, etc?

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
    //
    // ToDo: Should all of the setters take Option<Thing>, after
    // all? I feel like we decided to take Thing over Option<Thing>
    // because it is convenient for the caller, but it also means
    // the caller can't turn Thing back into None if he wants to.
    // Once you've called set_events(), for example, you can never
    // turn self.events back into None. The best you can do is set
    // it again with an empty Vec.
    pub fn api_key(&self) -> Option<String> {
        self.api_key.clone()
    }

    pub fn set_api_key(&mut self, key: &str) -> &mut Self {
        self.api_key = Some(key.into());

        self
    }

    // Getter only. This is set immutably by BsClientBuilder.
    pub fn client_type(&self) -> BsClientType {
        self.options.client_type
    }

    pub fn endpoint(&self) -> Option<String> {
        self.options.endpoint.clone()
    }

    pub fn set_endpoint(&mut self, endpoint: String) -> &mut Self {
        self.options.endpoint = Some(endpoint);

        self
    }

    pub fn events(&self) -> Option<Vec<BsEventError>> {
        self.events.clone()
    }

    pub fn set_events(&mut self, events: Vec<BsEventError>) -> &mut Self {
        self.events = Some(events);

        self
    }

    pub fn headers(&self) -> Option<HashMap<String, String>> {
        self.options.headers.clone()
    }

    pub fn headers_mut(&mut self) -> Option<&mut HashMap<String, String>> {
        self.options.headers.as_mut()
    }

    pub fn add_header(&mut self, header_name: String, header_value: String)
        -> &mut Self
    {
        // ToDo: I'm not thrilled with running this check every time this
        // function is called, not to mention silently initializing the
        // headers HashMap, but I'm even less thrilled with the idea of
        // forcing the user to check the state of the map before adding
        // things to it it, or else risk having this function panic.
        // Alternatives?
        if self.options.headers.is_none() {
            self.options.headers = Some(HashMap::new());
        }

        let headers = self.headers_mut().unwrap();
        headers.insert(header_name, header_value);

        self
    }

    pub fn host(&self) -> Option<String> {
        self.options.host.clone()
    }

    pub fn set_host(&mut self, host: String) -> &mut Self {
        self.options.host = Some(host);

        self
    }

    pub fn notifier(&self) -> Option<&BsNotifier> {
        self.notifier.as_ref()
    }

    pub fn set_notifier(&mut self, notifier: BsNotifier) -> &mut Self {
        self.notifier = Some(notifier);

        self
    }

    pub fn payload_version(&self) -> String {
        if self.payload_version_override.is_some() {
            self.payload_version_override.clone().unwrap()
        } else {
            self.payload_version.clone()
        }
    }

    pub fn set_payload_version(&mut self, payload_version: String) -> &mut Self {
        self.payload_version_override = Some(payload_version);

        self
    }

    pub fn port(&self) -> Option<u16> {
        self.options.port
    }

    pub fn set_port(&mut self, port: u16) -> &mut Self {
        self.options.port = Some(port);

        self
    }
    pub fn scheme(&self) -> Option<String> {
        self.options.scheme.clone()
    }

    pub fn set_scheme(&mut self, scheme: String) -> &mut Self {
        self.options.scheme = Some(scheme);

        self
    }

    pub fn url(&self) -> Option<Url> {
        self.options.url.clone()
    }

    pub fn url_mut(&mut self) -> Option<&mut Url> {
        self.options.url.as_mut()
    }

    pub fn set_url(&mut self, url: Url) -> &mut Self {
        self.options.url = Some(url);

        self
    }
}

pub struct BsClientErrorBuilderInternal {
    pub builder_internal: BsClientBuilderInternal
}

impl BsClientErrorBuilderInternal {
    pub fn reqwest(self) -> BsClientBuilderReqwestError {
        BsClientBuilderReqwestError {
            client_builder: ReqwestClientBuilder::default(),
            options: self.builder_internal.options.clone(),
            api_key: self.api_key.clone(),
            payload_version: self.payload_version_override.clone().unwrap_or(
                self.payload_version.clone()
            ),
            notifier: self.notifier.clone(),
            events: self.events.clone()
        }
    }
}

impl Deref for BsClientErrorBuilderInternal {
    type Target = BsClientBuilderInternal;

    fn deref(&self) -> &Self::Target {
        &self.builder_internal
    }
}

impl DerefMut for BsClientErrorBuilderInternal {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.builder_internal
    }
}

pub struct BsClientSessionBuilderInternal {
    pub builder_internal: BsClientBuilderInternal
}


mod test {
    use super::*;

    fn create_error_client_builder() -> BsClientBuilderInternal {
        BsClientBuilderInternal {
            options: BsClientBuilderOptions {
                client_type: BsClientType::Error,
                scheme: None,
                url: None,
                host: None,
                port: None,
                endpoint: None,
                headers: None
            },
            api_key: None,
            payload_version_override: None,
            payload_version: "ver_error".into(),

            notifier: None,
            events: None
        }
    }

    fn create_session_client_builder() -> BsClientBuilderInternal {
        BsClientBuilderInternal {
            options: BsClientBuilderOptions {
                client_type: BsClientType::Session,
                scheme: None,
                url: None,
                host: None,
                port: None,
                endpoint: None,
                headers: None
            },
            api_key: None,
            payload_version_override: None,
            payload_version: "ver_session".into(),
            notifier: None,
            events: None
        }
    }

    #[test]
    pub fn test_create_error_client_builder() {
        let builder = create_error_client_builder();

        assert_eq!(builder.client_type(), BsClientType::Error);
        assert_eq!(builder.payload_version(), "ver_error".to_string());
    }

    #[test]
    pub fn test_create_session_client_builder() {
        let builder = create_session_client_builder();

        assert_eq!(builder.client_type(), BsClientType::Session);
        assert_eq!(builder.payload_version(), "ver_session".to_string());
    }
}
