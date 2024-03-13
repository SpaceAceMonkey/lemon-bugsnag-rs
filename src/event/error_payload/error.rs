use std::collections::HashMap;

use serde::Serialize;

use crate::{event::{thread::EventThread, event_severity::EventSeverity, severity_reason::SeverityReason, user::User}, error::BuilderError};

use super::{exception::Exception, breadcrumb::Breadcrumb, request::Request, app::App, device::Device, session::EventSession, feature_flag::FeatureFlag};

#[derive(Debug, Default, Clone, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub exceptions: Vec<Exception>,
    pub breadcrumbs: Option<Vec<Breadcrumb>>,
    pub request: Option<Request>,
    pub threads: Option<Vec<EventThread>>,
    pub context: Option<String>,
    pub grouping_hash: Option<String>,
    pub unhandled: Option<bool>,
    pub severity: Option<EventSeverity>,
    pub severity_reason: Option<SeverityReason>,
    pub project_packages: Option<Vec<String>>,
    pub user: Option<User>,
    pub app: Option<App>,
    pub device: Option<Device>,
    pub session: Option<EventSession>,
    pub feature_flags: Option<Vec<FeatureFlag>>,
    pub meta_data: Option<HashMap<String, String>>,
}

impl Event {
    pub fn builder() -> EventBuilder {
        EventBuilder::default()
    }
}

impl Into<Option<Vec<Event>>> for Event {
    fn into(self) -> Option<Vec<Event>> {
        Some([self].into())
    }
}

#[derive(Default)]
pub struct EventBuilder {
    error_event: Event,
    exceptions: Option<Vec<Exception>>
}

impl EventBuilder {
    pub fn set_exceptions(
        &mut self,
        exceptions: impl Into<Vec<Exception>>
    ) -> &mut Self {
        self.exceptions = Some(exceptions.into());

        self
    }

    pub fn set_breadcrumbs(
        &mut self,
        breadcrumbs: impl Into<Vec<Breadcrumb>>
    ) -> &mut Self {
        self.error_event.breadcrumbs = Some(breadcrumbs.into());

        self
    }

    pub fn set_request(
        &mut self,
        request: Request
    ) -> &mut Self {
        self.error_event.request = Some(request);

        self
    }

    pub fn set_threads(
        &mut self,
        threads: impl Into<Vec<EventThread>>
    ) -> &mut Self {
        self.error_event.threads = Some(threads.into());

        self
    }

    pub fn set_context(
        &mut self,
        context: impl Into<String>
    ) -> &mut Self {
        self.error_event.context = Some(context.into());

        self
    }

    pub fn set_grouping_hash(
        &mut self,
        grouping_hash: impl Into<String>
    ) -> &mut Self {
        self.error_event.grouping_hash = Some(grouping_hash.into());

        self
    }

    pub fn set_unhandled(
        &mut self,
        unhandled: bool
    ) -> &mut Self {
        self.error_event.unhandled = Some(unhandled);

        self
    }

    pub fn set_severity(
        &mut self,
        severity: EventSeverity
    ) -> &mut Self {
        self.error_event.severity = Some(severity);

        self
    }

    pub fn set_severity_reason(
        &mut self,
        severity_reason: SeverityReason
    ) -> &mut Self {
        self.error_event.severity_reason = Some(severity_reason);

        self
    }

    pub fn set_project_packages(
        &mut self,
        project_packages: Vec<String>
    ) -> &mut Self {
        self.error_event.project_packages = Some(project_packages);

        self
    }

    pub fn set_user(
        &mut self,
        user: User
    ) -> &mut Self {
        self.error_event.user = Some(user);

        self
    }

    pub fn set_app(
        &mut self,
        app: App
    ) -> &mut Self {
        self.error_event.app = Some(app);

        self
    }

    pub fn set_device(
        &mut self,
        device: Device
    ) -> &mut Self {
        self.error_event.device = Some(device);

        self
    }

    pub fn set_session(
        &mut self,
        session: EventSession
    ) -> &mut Self {
        self.error_event.session = Some(session);

        self
    }

    pub fn set_feature_flags(
        &mut self,
        feature_flags: impl Into<Vec<FeatureFlag>>
    ) -> &mut Self {
        self.error_event.feature_flags = Some(feature_flags.into());

        self
    }

    pub fn set_meta_data(
        &mut self,
        meta_data: HashMap<String, String>
    ) -> &mut Self {
        self.error_event.meta_data = Some(meta_data);

        self
    }

    pub fn build(&mut self) -> Result<Event, BuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.exceptions.is_none() {
            missing_fields.push("exceptions".into());
        }

        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField("EventBuilder", missing_fields))
        } else {
            self.error_event.exceptions = self.exceptions.clone().unwrap();

            Ok(self.error_event.clone())
        }
    }
}

impl Into<Vec<Event>> for Event {
    fn into(self) -> Vec<Event> {
        todo!()
    }
}


// impl<T> Into<Vec<Event>> for T 
// where
//     T: AsRef<[Event]>
// {
//     fn into(self) -> Vec<Event> {
//         todo!()
//     }
// }