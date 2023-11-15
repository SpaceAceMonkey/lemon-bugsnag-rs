use serde::Serialize;

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BsEventSeverityReasonAttribute {
    error_type: Option<String>,
    level: Option<String>,
    signal_type: Option<String>,
    violation_type: Option<String>,
    error_class: Option<String>,
    framework: Option<String>,
    exception_class: Option<String>
}