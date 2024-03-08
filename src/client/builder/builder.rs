use std::{collections::HashMap, ops::{Deref, DerefMut}, str::FromStr};
use url::Url;
use crate::{client::{ClientType}, error::{Error, ErrorType}, event::{notifier::Notifier, error_payload::{error::Event, exception::Exception, app::App}, stack_trace::StackTrace, event_severity::EventSeverity}};

// #[cfg(all(feature = "reqwest", feature = "async"))]
// use reqwest::ClientBuilder as ReqwestClientBuilder;
// #[cfg(all(feature = "reqwest", feature = "async"))]
// use super::reqwest::error_async::ClientBuilderReqwestErrorAsync;

// #[cfg(all(feature = "reqwest", feature = "sync"))]
// use reqwest::blocking::ClientBuilder as ReqwestBlockingClientBuilder;
// #[cfg(all(feature = "reqwest", feature = "sync"))]
// use super::reqwest::error_sync::ClientBuilderReqwestErrorSync;

#[cfg(feature = "reqwest")]
use super::sync_decider::ReqwestErrorDecider;

/// Options struct common to all BugSnag client builders in this library.
#[derive(Clone, Debug)]
pub struct BuilderOptions {
    pub(crate) client_type: ClientType,
    pub(crate) scheme: Option<String>,
    pub(crate) url: Option<Url>,
    pub(crate) host: Option<String>,
    pub(crate) port: Option<u16>,
    pub(crate) endpoint: Option<String>,
    pub(crate) headers: Option<HashMap<String, String>>
}


/// The top-level client builder, primarily used to
/// stub out and return an API-specific client
/// builder. For example, error() and session() to
/// retrieve builders for the BugSnag error-reporting
/// and session APIs, respectively.
pub struct ClientBuilder;

impl ClientBuilder {
    /// Return a client builder for the BugSnag error-reporting
    /// API using sane defaults.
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
                notifier: None,
                events: None
            }
        }
    }

    /// Return a client builder for the BugSnag session API
    /// using sane defaults.
    pub fn session(self) -> SessionClientBuilderInternal {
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
                notifier: None,
                events: None
            }
        }
    }
}


/// Trait to be implemented by builders specific to various backend providers,
/// such as Reqwest and Ureq. See client::reqwest_*_*. 
pub trait BackendBuilderTrait<T, E> {
    fn build(self) -> Result<T, E>;
}

/// Provides a default implementation for combining BuilderOptions with
/// an existing URL. With this implementation, if both the url field
/// and individual URL pieces, such as the host, port, etc, have been
/// set, the individual pieces are applied to the url field.
/// 
/// It is recommended that you use this cobble() function when
/// implementing additional backends unless you have specific
/// requirements that make doing so impossible. That way, all backends
/// generate the same URL given the same options.
/// 
/// # Example:
/// ```
/// use lemon_bugsnag_rs::client::builder::ClientBuilder;
/// use url::Url;
/// let mut cb = ClientBuilder::error();
/// cb.set_url(Url::parse("https://www.example.com:4000/endpoint").unwrap());
/// cb.set_host("some.host.com").set_endpoint("/new_endpoint");
/// ```
/// Using the code above, the final URL that data will be POSTed to is
/// https://some.host.com:4000/new_endpoint.
pub(crate) struct Cobbler {}
impl Cobbler {
    pub(crate) fn cobble(options: BuilderOptions) -> Result<Url, crate::error::Error> {
        let url = if options.url.is_some() {
            let mut url = options.url.clone().unwrap();
            if options.scheme.is_some() {
                if url.set_scheme(options.scheme.clone().unwrap().as_str()).is_err() {
                    return Err(Error::new(
                        ErrorType::Unknown,
                        "Error setting URL scheme".to_string(),
                        None
                    ))
                }
            }

            if options.host.is_some() {
                url.set_host(options.host.clone().as_deref())?;
            }

            if options.port.is_some() {
                if url.set_port(options.port.clone()).is_err() {
                    return Err(Error::new(
                        ErrorType::Unknown,
                        "Error setting URL port".to_string(),
                        None
                    ))
                }
            }

            if options.endpoint.is_some() {
                url.set_path(options.endpoint.clone().as_deref().unwrap());
            }

            url
        } else {
            let mut cobbled: String = String::new();
            match &options.scheme {
                Some(scheme) => {
                    cobbled.push_str(&scheme);
    
                    if !scheme.ends_with("://") {
                        cobbled.push_str(&"://");
                    }
                },
                None => (),
            }

            match &options.host {
                Some(host) => cobbled.push_str(&host),
                None => (),
            }
    
            match options.port {
                Some(port) => cobbled.push_str(&format!(":{}", port)),
                None => (),
            }
    
            match &options.endpoint {
                Some(endpoint) => {
                    if !endpoint.starts_with("/") {
                        cobbled.push_str(&"/".to_string());
                    }
    
                    cobbled.push_str(&endpoint);
                },
                None => todo!(),
            }

            Url::parse(&cobbled)?
        };

        Ok(url)
    }
}


/// This builder allows the configuration of values that are common
/// to all or most of the BugSnag APIs we support. It will be
/// shared among the API-specific client builders.
/// Deref can be implemented on the API-specific structs to make
/// configuration of the underlying ClientBuilderInternal
/// transparent to the caller.
#[derive(Clone, Debug)]
pub struct  ClientBuilderInternal {
    pub(crate) options: BuilderOptions,
    pub(crate) api_key: Option<String>,
    pub(crate) payload_version: String,
    pub(crate) payload_version_override: Option<String>,
    pub(crate) notifier: Option<Notifier>,
    pub(crate) events: Option<Vec<Event>>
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

    /// Creates a valid error payload with backtrace from a minimal
    /// configuration.
    pub fn configure(
        &mut self,
        api_key: impl Into<String>,
        error_class: impl Into<String>,
        error_message: impl Into<String>,
        severity: EventSeverity,
        name: impl Into<String>,
        version: impl Into<String>,
        url: impl Into<String>,
        app_type: Option<String>,
        release_stage: Option<String>,
        // Not currently used. Reserved for future implementation of
        // including/excluding paths from stack traces.
        // ToDo: Implement source directory
        // source_directory: Option<String>
    ) -> &mut Self {
        let (name, version, url)
            : (String, String, String)
            = (name.into(), version.into(), url.into());
            
        self.api_key = Some(api_key.into());

        self.notifier = Some(
            Notifier {
                name: name.clone(),
                version: version.clone(),
                url: url.clone(),
                dependencies: None
            }
        );

        let events: Vec<Event> = [Event {
            exceptions: [
                Exception {
                    error_class: error_class.into(),
                    message: Some(error_message.into()),
                    stack_trace: StackTrace::grab(),
                    runtime_type: None,
                }
            ].into(),
            breadcrumbs: None,
            request: None,
            threads: None,
            context: None,
            grouping_hash: None,
            unhandled: None,
            severity: Some(severity),
            severity_reason: None,
            project_packages: None,
            user: None,
            app: {
                if app_type.is_some() || release_stage.is_some() {
                    Some(App {
                        id: Some(name),
                        version: Some(version),
                        version_code: None,
                        bundle_version: None,
                        code_bundle_id: None,
                        build_uuid: None,
                        release_stage: release_stage,
                        app_type: app_type,
                        dsym_uuids: None,
                        duration: None,
                        duration_in_foreground: None,
                        in_foreground: None,
                        is_launching: None,
                        binary_arch: None,
                        running_on_rosetta: None,
                    })
                } else {
                    None
                }
            },
            device: None,
            session: None,
            feature_flags: None,
            meta_data: None,
        }].into();

        match self.events.as_mut() {
            Some(current_events) => current_events.extend(events),
            None => {
                self.events = Some(events.into())
            },
        }

        self
    }

    pub fn endpoint(&self) -> Option<String> {
        self.options.endpoint.clone()
    }

    pub fn set_endpoint<'a>(&mut self, endpoint: impl Into<Option<&'a str>>) -> &mut Self {
        self.options.endpoint = endpoint.into().map(|s| s.to_string());

        self
    }

    pub fn events(&self) -> Option<Vec<Event>> {
        self.events.clone()
    }

    pub fn set_events(&mut self, events: impl Into<Option<Vec<Event>>>) -> &mut Self {
        self.events = events.into();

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

    pub fn notifier(&self) -> Option<&Notifier> {
        self.notifier.as_ref()
    }

    pub fn set_notifier(&mut self, notifier: impl Into<Option<Notifier>>) -> &mut Self {
        self.notifier = notifier.into();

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
impl ClientBuilderInternal {
    pub fn api_key_mut(&mut self) -> &mut Option<String> {
        &mut self.api_key
    }

    pub fn endpoint_mut(&mut self) -> &mut Option<String> {
        &mut self.options.endpoint
    }

    pub fn events_mut(&mut self) -> &mut Option<Vec<Event>> {
        &mut self.events
    }

    pub fn headers_mut(&mut self) -> &mut Option<HashMap<String, String>> {
        &mut self.options.headers
    }

    pub fn host_mut(&mut self) -> &mut Option<String> {
        &mut self.options.host
    }

    pub fn notifier_mut(&mut self) -> &mut Option<Notifier> {
        &mut self.notifier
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


/// Builder specific to the BugSnag error-reporting API
#[derive(Debug)]
pub struct ErrorClientBuilderInternal {
    pub(crate) builder_internal: ClientBuilderInternal
}

impl ErrorClientBuilderInternal {
    #[cfg(feature = "reqwest")]
    pub fn reqwest(self) -> ReqwestErrorDecider {
        use super::sync_decider::SyncDeciderInternal;

        ReqwestErrorDecider {
            internal: SyncDeciderInternal {
                builder: self.clone(),
            },
        }
    }
}

impl Deref for ErrorClientBuilderInternal {
    type Target = ClientBuilderInternal;

    fn deref(&self) -> &Self::Target {
        &self.builder_internal
    }
}

impl DerefMut for ErrorClientBuilderInternal {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.builder_internal
    }
}

/// Builder specific to the sessions API.
pub struct SessionClientBuilderInternal {
    pub(crate) builder_internal: ClientBuilderInternal
}

impl Deref for SessionClientBuilderInternal {
    type Target = ClientBuilderInternal;

    fn deref(&self) -> &Self::Target {
        &self.builder_internal
    }
}

impl DerefMut for SessionClientBuilderInternal {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.builder_internal
    }
}


// ToDo: Tests
// mod test {
//     use super::*;

//     fn create_error_client_builder() -> ClientBuilderInternal {
//         ClientBuilderInternal {
//             options: BuilderOptions {
//                 client_type: ClientType::Error,
//                 scheme: None,
//                 url: None,
//                 host: None,
//                 port: None,
//                 endpoint: None,
//                 headers: None
//             },
//             api_key: None,
//             payload_version_override: None,
//             payload_version: "ver_error".into(),

//             notifier: None,
//             events: None
//         }
//     }

//     fn create_session_client_builder() -> ClientBuilderInternal {
//         ClientBuilderInternal {
//             options: BuilderOptions {
//                 client_type: ClientType::Session,
//                 scheme: None,
//                 url: None,
//                 host: None,
//                 port: None,
//                 endpoint: None,
//                 headers: None
//             },
//             api_key: None,
//             payload_version_override: None,
//             payload_version: "ver_session".into(),
//             notifier: None,
//             events: None
//         }
//     }

//     #[test]
//     pub fn test_create_error_client_builder() {
//         let builder = create_error_client_builder();

//         assert_eq!(builder.client_type(), ClientType::Error);
//         assert_eq!(builder.payload_version(), "ver_error".to_string());
//     }

//     #[test]
//     pub fn test_create_session_client_builder() {
//         let builder = create_session_client_builder();

//         assert_eq!(builder.client_type(), ClientType::Session);
//         assert_eq!(builder.payload_version(), "ver_session".to_string());
//     }
// }
