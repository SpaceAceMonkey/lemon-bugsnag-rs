use std::ops::{Deref, DerefMut};

#[cfg(feature = "ureq")]
use ureq::AgentBuilder;

use crate::common::builder::client_builder_internal::ClientBuilderInternal;
use crate::common::traits::sync_decider::SyncDeciderInternal;
use super::payload::events::app::App;
use super::payload::events::enums::severity::Severity;
use super::payload::events::exception::Exception;
use super::payload::events::stack_trace::StackTrace;
use super::reqwest::builder::decider::ReqwestErrorDecider;
use super::ureq::builder::sync::ClientBuilderUreqErrorSync;

use super::payload::{Event, Notifier};

/// Builder specific to the BugSnag error-reporting API
#[derive(Clone, Debug)]
pub struct ErrorClientBuilderInternal {
    pub(crate) builder_internal: ClientBuilderInternal,
    pub(crate) notifier: Option<Notifier>,
    pub(crate) events: Option<Vec<Event>>
}

impl ErrorClientBuilderInternal {
    #[cfg(feature = "reqwest")]
    pub fn reqwest(self) -> ReqwestErrorDecider {
        ReqwestErrorDecider {
            internal: SyncDeciderInternal {
                builder: self.clone(),
            },
        }
    }

    #[cfg(feature = "ureq")]
    pub fn ureq(self) -> ClientBuilderUreqErrorSync {
        ClientBuilderUreqErrorSync {
            client_builder: AgentBuilder::new(),
            options: self.options.clone(),
            api_key: self.api_key.clone(),
            payload_version: self.payload_version_override.clone().unwrap_or(
                self.payload_version.clone()
            ),
            notifier: self.notifier.clone(),
            events: self.events.clone()
        }
    }

    pub fn notifier(&self) -> Option<&Notifier> {
        self.notifier.as_ref()
    }

    pub fn set_notifier(&mut self, notifier: impl Into<Option<Notifier>>) -> &mut Self {
        self.notifier = notifier.into();

        self
    }

    pub fn events(&self) -> Option<Vec<Event>> {
        self.events.clone()
    }

    pub fn set_events(&mut self, events: impl Into<Option<Vec<Event>>>) -> &mut Self {
        self.events = events.into();

        self
    }

    pub fn events_mut(&mut self) -> &mut Option<Vec<Event>> {
        &mut self.events
    }

    pub fn notifier_mut(&mut self) -> &mut Option<Notifier> {
        &mut self.notifier
    }

    /// Creates a valid error payload with backtrace from a minimal
    /// configuration.
    pub fn configure(
        &mut self,
        api_key: impl Into<String>,
        error_class: impl Into<String>,
        error_message: impl Into<String>,
        severity: Severity,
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