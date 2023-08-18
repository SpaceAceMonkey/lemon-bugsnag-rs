use super::{bs_event_stack_trace::BsEventStackTrace, bs_enum_event_runtime_type::BsEnumEventRuntimeType};



pub struct BsEventErrorException {
    pub error_class: String,
    pub message: Option<String>,
    pub stack_traces: Vec<BsEventStackTrace>,
    pub runtime_type: BsEnumEventRuntimeType
}