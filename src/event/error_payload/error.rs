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
        breadcrumbs: impl Into<Option<Vec<Breadcrumb>>>
    ) -> &mut Self {
        self.error_event.breadcrumbs = breadcrumbs.into();

        self
    }

    pub fn set_request(
        &mut self,
        request: impl Into<Option<Request>>
    ) -> &mut Self {
        self.error_event.request = request.into();

        self
    }

    pub fn set_threads(
        &mut self,
        threads: impl Into<Option<Vec<EventThread>>>
    ) -> &mut Self {
        self.error_event.threads = threads.into();

        self
    }

    pub fn set_context<'a>(
        &mut self,
        context: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.error_event.context = context.into().map(|item| item.into());

        self
    }

    pub fn set_grouping_hash<'a>(
        &mut self,
        grouping_hash: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.error_event.grouping_hash = grouping_hash.into().map(|item| item.into());

        self
    }

    pub fn set_unhandled(
        &mut self,
        unhandled: impl Into<Option<bool>>
    ) -> &mut Self {
        self.error_event.unhandled = unhandled.into();
        
        self
    }

    pub fn set_severity(
        &mut self,
        severity: impl Into<Option<EventSeverity>>
    ) -> &mut Self {
        self.error_event.severity = severity.into();

        self
    }

    pub fn set_severity_reason(
        &mut self,
        severity_reason: impl Into<Option<SeverityReason>>
    ) -> &mut Self {
        self.error_event.severity_reason = severity_reason.into();

        self
    }

    pub fn set_project_packages<'a>(
        &mut self,
        project_packages: impl Into<Option<Vec<&'a str>>>
    ) -> &mut Self {
        self.error_event.project_packages = project_packages.into().map(
            |vec| vec.into_iter().map(|item| item.into()).collect()
        );

        self
    }

    pub fn set_user(
        &mut self,
        user: impl Into<Option<User>>
    ) -> &mut Self {
        self.error_event.user = user.into();

        self
    }

    pub fn set_app(
        &mut self,
        app: impl Into<Option<App>>
    ) -> &mut Self {
        self.error_event.app = app.into();

        self
    }

    pub fn set_device(
        &mut self,
        device: impl Into<Option<Device>>
    ) -> &mut Self {
        self.error_event.device = device.into();

        self
    }

    pub fn set_session(
        &mut self,
        session: impl Into<Option<EventSession>>
    ) -> &mut Self {
        self.error_event.session = session.into();

        self
    }

    pub fn set_feature_flags(
        &mut self,
        feature_flags: impl Into<Option<Vec<FeatureFlag>>>
    ) -> &mut Self {
        self.error_event.feature_flags = feature_flags.into();

        self
    }

    pub fn set_meta_data<'a>(
        &mut self,
        meta_data: impl Into<Option<HashMap<&'a str, &'a str>>>
    ) -> &mut Self {
        self.error_event.meta_data = 
        meta_data
            .into()
            .map(|item| {
                item
                    .into_iter()
                    .map(|(key, value)| {
                        (key.into(), value.into())
                    })
                    .collect()
            });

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