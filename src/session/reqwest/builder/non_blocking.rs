use reqwest::{
    header::{HeaderMap, HeaderName, HeaderValue},
    ClientBuilder,
};

use crate::{
    common::{
        builder::{builder_options::BuilderOptions, error::BuilderError},
        cobbler::Cobbler,
        error::{Error, ErrorStack},
        traits::backend_builder::BackendBuilderTrait,
    },
    session::{
        payload::{
            app::App, device::Device, notifier::Notifier, session_count::SessionCount,
            sessions::Session, Payload,
        },
        reqwest::client::non_blocking::ReqwestSessionAsync,
    },
};

pub struct ClientBuilderReqwestSessionAsync {
    pub client_builder: ClientBuilder,
    pub(crate) options: BuilderOptions,
    pub(crate) api_key: Option<String>,
    pub(crate) payload_version: String,
    pub(crate) notifier: Option<Notifier>,
    pub(crate) app: Option<App>,
    pub(crate) device: Option<Device>,
    pub(crate) sessions: Option<Vec<Session>>,
    pub(crate) session_counts: Option<Vec<SessionCount>>,
}

// #[cfg(all(feature = "reqwest", feature = "async"))]
// impl BackendBuilderTrait<ReqwestSessionDecider, Error> for ClientBuilderReqwestSessionAsync {}

impl BackendBuilderTrait<ReqwestSessionAsync, ErrorStack> for ClientBuilderReqwestSessionAsync {
    fn build(mut self) -> Result<ReqwestSessionAsync, ErrorStack> {
        let mut error_stack = ErrorStack::default();
        let mut missing_fields: Vec<&str> = Vec::new();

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
            missing_fields.push("api_key");
        }

        // Ideally, this would be set at the moment send() is called. However, doing that
        // would require us to build the client inside the send() function, because once
        // the client is built, you cannot modify the headers. This is just how Reqwest
        // works.
        let time = chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        headers.insert("Bugsnag-Sent-At".into(), time);

        if self.notifier.is_none() {
            missing_fields.push("notifier");
        }

        if missing_fields.len() > 0 {
            error_stack.errors.push(
                BuilderError::MissingField(
                    "BackendBuilderTrait<ReqwestSessionAsync, ErrorStack>",
                    missing_fields,
                )
                .into(),
            );
        }

        if self.sessions.is_some() && self.session_counts.is_some() {
            let mut conflicting_fields: Vec<&str> = Vec::new();
            conflicting_fields.push("sessions");
            conflicting_fields.push("session_counts");
            error_stack.errors.push(
                BuilderError::ConflictingField(
                    "BackendBuilderTrait<ReqwestSessionAsync, ErrorStack>",
                    conflicting_fields,
                )
                .into(),
            );
        }

        match &self.app {
            Some(app) => {
                if app.version_code.is_some() && app.bundle_version.is_some() {
                    let mut conflicting_fields: Vec<&str> = Vec::new();
                    conflicting_fields.push("app.version_code");
                    conflicting_fields.push("app.bundle_version");
                    error_stack.errors.push(
                        BuilderError::ConflictingField(
                            "BackendBuilderTrait<ReqwestSessionAsync, ErrorStack>",
                            conflicting_fields,
                        )
                        .into(),
                    );
                }
            }
            None => (),
        }

        if error_stack.errors.len() == 0 {
            let client = self
                .client_builder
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
                notifier: self.notifier.unwrap(),
                app: self.app,
                device: self.device,
                sessions: self.sessions,
                session_counts: self.session_counts,
            };

            let url = Cobbler::cobble(self.options)?;

            Ok(ReqwestSessionAsync {
                url,
                client,
                payload,
            })
        } else {
            Err(error_stack)
        }
    }
}
