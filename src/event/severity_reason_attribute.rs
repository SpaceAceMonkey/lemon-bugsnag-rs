use serde::Serialize;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SeverityReasonAttribute {
    pub error_type: Option<String>,
    pub level: Option<String>,
    pub signal_type: Option<String>,
    pub violation_type: Option<String>,
    pub error_class: Option<String>,
    pub framework: Option<String>,
    pub exception_class: Option<String>
}