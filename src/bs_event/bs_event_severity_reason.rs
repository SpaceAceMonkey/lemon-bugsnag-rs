use serde::Serialize;

use super::{bs_enum_event_severity_reason_type::BsEnumEventSeverityReasonType, bs_event_severity_reason_attribute::BsEventSeverityReasonAttribute};

#[derive(Clone, Serialize)]
pub struct BsEventSeverityReason {
    pub severity_reason_type: Option<BsEnumEventSeverityReasonType>,
    pub attributes: Option<BsEventSeverityReasonAttribute>,
    pub unandled_overridden: Option<bool>
}