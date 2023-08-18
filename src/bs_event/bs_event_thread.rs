use super::{bs_event_stack_trace::BsEventStackTrace, bs_enum_event_runtime_type::BsEnumEventRuntimeType};

pub struct BsEventThread {
    pub id: Option<String>,
    pub name: Option<String>,
    pub error_reporting_thread: Option<bool>,
    pub stack_trace: Option<Vec<BsEventStackTrace>>,
    pub state: Option<String>,
    pub runtime_type: Option<BsEnumEventRuntimeType>
}

