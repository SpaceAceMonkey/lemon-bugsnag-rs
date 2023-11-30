use serde::Serialize;

use super::{bs_event_stack_trace::BsEventStackTrace, bs_enum_event_runtime_type::BsEnumEventRuntimeType, bs_event_error_exception_builder::BsEventErrorExceptionBuilder};

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BsEventErrorException {
    pub error_class: String,
    pub message: Option<String>,
    #[serde(rename = "stacktrace")]
    pub stack_trace: Vec<BsEventStackTrace>,
    #[serde(rename(serialize = "type"))]
    pub runtime_type: Option<BsEnumEventRuntimeType>
}

impl BsEventErrorException {
    pub fn builder() -> BsEventErrorExceptionBuilder {
        BsEventErrorExceptionBuilder::default()
    }
}