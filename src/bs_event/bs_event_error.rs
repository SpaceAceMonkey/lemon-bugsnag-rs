use std::collections::HashMap;

use serde::Serialize;

use crate::bs_common::bs_user::BsUser;

use super::{bs_event_error_exception::BsEventErrorException, bs_event_error_breadcrumb::BsEventErrorBreadcrumb, bs_event_error_request::BsEventErrorRequest, bs_event_thread::BsEventThread, bs_enum_event_runtime_type::BsEnumEventRuntimeType, bs_enum_event_severity::BsEnumEventSeverity, bs_event_severity_reason::BsEventSeverityReason, bs_event_error_app::BsEventErrorApp, bs_event_error_device::BsEventErrorDevice, bs_event_error_session::BsEventErrorSession, bs_event_error_feature_flag::BsEventErrorFeatureFlag, bs_event_error_builder::BsEventErrorBuilder};

#[derive(Default, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BsEventError {
    pub exceptions: Vec<BsEventErrorException>,
    pub breadcrumbs: Option<Vec<BsEventErrorBreadcrumb>>,
    pub request: Option<BsEventErrorRequest>,
    pub threads: Option<Vec<BsEventThread>>,
    pub context: Option<String>,
    pub grouping_hash: Option<String>,
    pub unhandled: Option<bool>,
    pub severity: Option<BsEnumEventSeverity>,
    pub severity_reason: Option<BsEventSeverityReason>,
    pub project_packages: Option<Vec<String>>,
    pub user: Option<BsUser>,
    pub app: Option<BsEventErrorApp>,
    pub device: Option<BsEventErrorDevice>,
    pub session: Option<BsEventErrorSession>,
    pub feature_flags: Option<Vec<BsEventErrorFeatureFlag>>,
    pub meta_data: Option<HashMap<String, String>>
}

impl BsEventError {
    pub fn builder() -> BsEventErrorBuilder {
        BsEventErrorBuilder::default()
    }
}