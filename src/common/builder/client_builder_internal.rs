use std::collections::HashMap;
use url::Url;

use crate::{common::client::client_type::ClientType, error::error_client_builder_internal::ErrorClientBuilderInternal};
use crate::session::session_client_builder_internal::SessionClientBuilderInternal;

use super::builder_options::BuilderOptions;


/// The top-level client builder, primarily used to stub out and return an
/// API-specific client builder. For example, error() and session() to retrieve
/// builders for the BugSnag error-reporting and session APIs, respectively.
pub struct ClientBuilder;

impl ClientBuilder {
    /// Return a client builder for the BugSnag error-reporting
    /// API using sane defaults.
    #[cfg(feature = "error-client")]
    pub fn error() -> ErrorClientBuilderInternal {
        ErrorClientBuilderInternal {
            builder_internal: ClientBuilderInternal {
                options: BuilderOptions {
                    client_type: ClientType::Error,
                    scheme: None,
                    url: Some(Url::parse("https://notify.bugsnag.com/").unwrap()),
                    host: None,
                    port: None,
                    endpoint: None,
                    headers: Some(HashMap::new())
                },
                api_key: None,
                payload_version: "5".into(),
                payload_version_override: None,
            },
            notifier: None,
            events: None
        }
    }

    /// Return a client builder for the BugSnag session API
    /// using sane defaults.
    #[cfg(feature = "session-client")]
    pub fn session() -> SessionClientBuilderInternal {
        let mut headers: HashMap<String, String> = HashMap::new();
        headers.insert("Bugsnag-Payload-Version".into(), "1.0".into());

        SessionClientBuilderInternal {
            builder_internal: ClientBuilderInternal {
                options: BuilderOptions {
                    client_type: ClientType::Session,
                    scheme: None,
                    url: Some(Url::parse("https://sessions.bugsnag.com/").unwrap()),
                    host: None,
                    port: None,
                    endpoint: None,
                    headers: Some(HashMap::new())
                },
                api_key: None,
                payload_version: "1.0".into(),
                payload_version_override: None,
            },
            notifier: None,
            app: None,
            device: None,
            sessions: None,
            session_counts: None
        }
    }
}


/// This builder allows the configuration of values that are common to all or
/// most of the BugSnag APIs we support. It will be shared among the
/// API-specific client builders. Deref can be implemented on the API-specific
/// structs to make configuration of the underlying ClientBuilderInternal
/// transparent to the caller.
#[derive(Clone, Debug)]
pub struct  ClientBuilderInternal {
    pub(crate) options: BuilderOptions,
    pub(crate) api_key: Option<String>,
    pub(crate) payload_version: String,
    pub(crate) payload_version_override: Option<String>,
}

impl ClientBuilderInternal {
    pub fn api_key(&self) -> Option<String> {
        self.api_key.clone()
    }

    pub fn set_api_key<'a>(&mut self, key: impl Into<Option<&'a str>>) -> &mut Self {
        self.api_key = key.into().map(|s| s.to_string());

        self
    }

    // Getter only. This is set immutably by BsClientBuilder.
    pub fn client_type(&self) -> ClientType {
        self.options.client_type
    }

    pub fn endpoint(&self) -> Option<String> {
        self.options.endpoint.clone()
    }

    pub fn set_endpoint<'a>(&mut self, endpoint: impl Into<Option<&'a str>>) -> &mut Self {
        self.options.endpoint = endpoint.into().map(|s| s.to_string());

        self
    }

    pub fn headers(&self) -> Option<HashMap<String, String>> {
        self.options.headers.clone()
    }

    pub fn add_header(&mut self, header_name: impl Into<String>, header_value: impl Into<String>)
        -> &mut Self
    {
        // I prefer this to making the caller check and initialize
        // the headers map.
        if self.options.headers.is_none() {
            self.options.headers = Some(HashMap::new());
        }

        self.options.headers
            .as_mut().unwrap().insert(header_name.into(), header_value.into());

        self
    }

    pub fn host(&self) -> Option<String> {
        self.options.host.clone()
    }

    pub fn set_host<'a>(&mut self, host: impl Into<Option<&'a str>>) -> &mut Self {
        self.options.host = host.into().map(|s| s.to_string());

        self
    }

    pub fn payload_version(&self) -> String {
        if self.payload_version_override.is_some() {
            self.payload_version_override.clone().unwrap()
        } else {
            self.payload_version.clone()
        }
    }

    pub fn set_payload_version<'a>(
        &mut self
        , payload_version: impl Into<Option<&'a str>>) -> &mut Self
    {
        self.payload_version_override = payload_version.into().map(|s| s.to_string());

        self
    }

    pub fn port(&self) -> Option<u16> {
        self.options.port
    }
    
    pub fn set_port(&mut self, port: impl Into<Option<u16>>) -> &mut Self {
        self.options.port = port.into();

        self
    }

    pub fn scheme(&self) -> Option<String> {
        self.options.scheme.clone()
    }

    pub fn set_scheme<'a>(&mut self, scheme: impl Into<Option<&'a str>>) -> &mut Self {
        self.options.scheme = scheme.into().map(|s| s.to_string());

        self
    }

    pub fn url(&self) -> Option<Url> {
        self.options.url.clone()
    }

    pub fn set_url(&mut self, url: impl Into<Option<Url>>) -> &mut Self {
        self.options.url = url.into();

        self
    }
}

#[cfg(feature = "mutable-getters")]
/// These might be going away. It turns out they don't provide as much value
/// as we'd hoped.
impl ClientBuilderInternal {
    pub fn api_key_mut(&mut self) -> &mut Option<String> {
        &mut self.api_key
    }

    pub fn endpoint_mut(&mut self) -> &mut Option<String> {
        &mut self.options.endpoint
    }

    pub fn headers_mut(&mut self) -> &mut Option<HashMap<String, String>> {
        &mut self.options.headers
    }

    pub fn host_mut(&mut self) -> &mut Option<String> {
        &mut self.options.host
    }

    // This function has the side-effect of setting payload_version_override
    // to the same value as payload_version when payload_version_override is
    // None. This is because None is not a valid value for payload_version,
    // but is a valid value for payload_version_override. The caller should
    // always receive a valid String when getting the required payload field.
    // With the getter, this is not a problem. We simply return the override
    // when it exists, and the underlying payload value when it does not.
    // In the case of this function, we need to return a reference to the
    // underlying data. We could return a reference to the value inside of
    // payload_version_override's Option<> when that Options is Some(String),
    // and a reference to payload_version when payload_version_override is
    // None, but we do not want the call to modify payload_version, only
    // payload_version_override. In order to always return a valid String
    // here, while also preventing the caller from modifying payload_version
    // directly (which would not compile, anyway, since payload_version is
    // not public), we first copy the value from payload_version to
    // payload_version_override before returning the mutable reference in
    // cases where payload_version_override is None.
    pub fn payload_version_mut(&mut self) -> &mut String {
        if self.payload_version_override.is_none() {
            self.payload_version_override = Some(self.payload_version.clone());
        }

        self.payload_version_override.as_mut().unwrap()
    }

    pub fn port_mut(&mut self) -> Option<&mut u16> {
        self.options.port.as_mut()
    }

    pub fn scheme_mut(&mut self) -> Option<&mut String> {
        self.options.scheme.as_mut()
    }

    pub fn url_mut(&mut self) -> Option<&mut Url> {
        self.options.url.as_mut()
    }
}




////////////////
// Tests
////////////////
#[cfg(test)]
mod test {
    // ToDo: See hash ce3ba250b783571a9bcc3686cda9efdb5aee5743 for code
    // and comments that illustrate the problem with moving all our
    // structs to use &strs instead of Strings.

    pub mod client_builder_internal_mutable_getters {
        use crate::error::payload::{events::{exception::Exception, stack_trace::StackTrace}, Event};
        use crate::test::test_utility::get_error_client_builder;

        #[test]
        pub fn test_mutable_getters() {
            let mut builder = get_error_client_builder();
            let from_some = "test_mutable_getters() from some";
            let from_none: Option<String> = None;
    
            assert_ne!(builder.api_key(), None);
            // match builder.api_key_mut() {
            //     Some(api_key) => api_key = Some(from_some.to_string()),
            //     None => (),
            // }
            // *endpoint = from_some.clone(),
            //     None => {builder.set_endpoint(from_none.clone());},
            // }
            assert_eq!(builder.endpoint(), from_none.clone());
    
            *builder.endpoint_mut() = from_some.to_string().into();
    
            assert_eq!(builder.endpoint(), Some(from_some.into()));
    
            // This is not intended to be an exhaustive test. We just want to show
            // that you can mutate pieces of the returned struct.
            assert_ne!(builder.events(), None);
            let exception_error_class = "test_mutable_getters() error class".to_string();
            let event_context = "test_mutable_getters() event context";
            let stack_trace_file = "test_mutable_getters() stack trace file".to_string();
            let stack_trace_line_number = 128;
            let stack_trace_method = "test_mutable_getters() stack trace method".to_string();
            let test_events: Vec<Event> = [Event::builder().set_exceptions(
                Exception::builder()
                .set_error_class(exception_error_class.as_str())
                .set_stack_trace(
                    StackTrace::builder()
                    .set_file(stack_trace_file.as_str())
                    .set_line_number(stack_trace_line_number)
                    .set_method(stack_trace_method.as_str())
                    .build().unwrap()
                )
                .build().unwrap()
            )
            .set_context(event_context)
            .build().unwrap()].into();
    
            match builder.events_mut() {
                Some(events) => {
                    *events = test_events.clone();
                },
                None => assert_eq!(true, false, "Unexpected None in events_mut().")
            }
            assert_eq!(builder.events(), Some(test_events))
        }
    }
}