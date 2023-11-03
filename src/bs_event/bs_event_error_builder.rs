use std::collections::HashMap;

use crate::{bs_common::{bs_user::BsUser, bs_session::BsSession}, bs_error::bs_enum_builder_error::BsEnumBuilderError};

use super::{bs_event_error_exception::BsEventErrorException, bs_event_error::BsEventError, bs_event_error_breadcrumb::BsEventErrorBreadcrumb, bs_event_error_request::BsEventErrorRequest, bs_event_thread::BsEventThread, bs_enum_event_severity::BsEnumEventSeverity, bs_event_severity_reason::BsEventSeverityReason, bs_app::BsApp, bs_event_error_app::BsEventErrorApp, bs_event_error_device::BsEventErrorDevice, bs_event_error_session::BsEventErrorSession, bs_event_error_feature_flag::BsEventErrorFeatureFlag};

#[derive(Default)]
pub struct BsEventErrorBuilder {
    error_event: BsEventError,
    exceptions: Option<Vec<BsEventErrorException>>
}

impl BsEventErrorBuilder {
    pub fn set_exceptions(
        &mut self,
        exceptions: Vec<BsEventErrorException>
    ) -> &mut Self {
        self.exceptions = exceptions.into();

        self
    }

    pub fn set_breadcrumbs(
        &mut self,
        breadcrumbs: impl Into<Vec<BsEventErrorBreadcrumb>>
    ) -> &mut Self {
        self.error_event.breadcrumbs = Some(breadcrumbs.into());

        self
    }

    pub fn set_request(
        &mut self,
        request: BsEventErrorRequest
    ) -> &mut Self {
        self.error_event.request = Some(request);

        self
    }

    pub fn set_threads(
        &mut self,
        threads: impl Into<Vec<BsEventThread>>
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
        severity: BsEnumEventSeverity
    ) -> &mut Self {
        self.error_event.severity = Some(severity);

        self
    }

    pub fn set_severity_reason(
        &mut self,
        severity_reason: BsEventSeverityReason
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
        user: BsUser
    ) -> &mut Self {
        self.error_event.user = Some(user);

        self
    }

    pub fn set_app(
        &mut self,
        app: BsEventErrorApp
    ) -> &mut Self {
        self.error_event.app = Some(app);

        self
    }

    pub fn set_device(
        &mut self,
        device: BsEventErrorDevice
    ) -> &mut Self {
        self.error_event.device = Some(device);

        self
    }

    pub fn set_session(
        &mut self,
        session: BsEventErrorSession
    ) -> &mut Self {
        self.error_event.session = Some(session);

        self
    }

    pub fn set_feature_flags(
        &mut self,
        feature_flags: impl Into<Vec<BsEventErrorFeatureFlag>>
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

    pub fn build(&mut self) -> Result<BsEventError, BsEnumBuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.exceptions.is_none() {
            missing_fields.push("exceptions".into());
        }

        if missing_fields.len() > 0 {
            Err(BsEnumBuilderError::MissingField(missing_fields))
        } else {
            self.error_event.exceptions = self.exceptions.clone().unwrap();

            Ok(self.error_event.clone())
        }
    }
}