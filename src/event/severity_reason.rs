use serde::Serialize;

use super::{enums::severity_reason_type::SeverityReasonType, severity_reason_attribute::SeverityReasonAttribute};


#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SeverityReason {
    #[serde(rename(serialize = "type"))]
    pub severity_reason_type: Option<SeverityReasonType>,
    pub attributes: Option<SeverityReasonAttribute>,
    pub unandled_overridden: Option<bool>
}