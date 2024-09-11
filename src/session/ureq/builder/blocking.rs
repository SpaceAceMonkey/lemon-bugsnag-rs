use ureq::AgentBuilder;

use crate::{
    common::{
        builder::{builder_options::BuilderOptions, error::BuilderError},
        cobbler::Cobbler,
        error::ErrorStack,
        traits::backend_builder::BackendBuilderTrait,
    },
    session::{
        payload::{
            app::App, device::Device, notifier::Notifier, session_counts::session_count::SessionCount,
            sessions::Session, Payload,
        },
        ureq::client::blocking::UreqSessionSync,
    },
};

pub struct ClientBuilderUreqSessionSync {
    pub client_builder: AgentBuilder,
    pub(crate) options: BuilderOptions,
    pub(crate) api_key: Option<String>,
    pub(crate) payload_version: String,
    pub(crate) notifier: Option<Notifier>,
    pub(crate) app: Option<App>,
    pub(crate) device: Option<Device>,
    pub(crate) sessions: Option<Vec<Session>>,
    pub(crate) session_counts: Option<Vec<SessionCount>>,
}

impl BackendBuilderTrait<UreqSessionSync, ErrorStack> for ClientBuilderUreqSessionSync {
    fn build(mut self) -> Result<UreqSessionSync, ErrorStack> {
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
            let url = Cobbler::cobble(self.options.clone())?;
            let mut request = self.client_builder.build().post(url.as_str());
            match self.options.headers {
                Some(headers) => {
                    for (header, value) in headers.into_iter() {
                        request = request.set(header.as_str(), value.as_str());
                    }
                }
                None => (),
            };

            let payload = Payload {
                notifier: self.notifier.unwrap(),
                app: self.app,
                device: self.device,
                sessions: self.sessions,
                session_counts: self.session_counts,
            };

            Ok(UreqSessionSync {
                url,
                request,
                payload,
            })
        } else {
          Err(error_stack)
        }
    }
}
