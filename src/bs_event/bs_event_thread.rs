use serde::Serialize;

use super::{bs_event_stack_trace::BsEventStackTrace, bs_enum_event_runtime_type::BsEnumEventRuntimeType, bs_event_thread_builder::BsEventThreadBuilder};

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BsEventThread {
    pub id: Option<String>,
    pub name: Option<String>,
    pub error_reporting_thread: Option<bool>,
    pub stack_trace: Option<Vec<BsEventStackTrace>>,
    pub state: Option<String>,
    #[serde(rename(serialize = "type"))]
    pub runtime_type: Option<BsEnumEventRuntimeType>
}

impl BsEventThread {
    pub fn builder() -> BsEventThreadBuilder {
        BsEventThreadBuilder::default()
    }
}

impl Into<Vec<BsEventThread>> for BsEventThread {
    fn into(self) -> Vec<BsEventThread> {
        [self].into()
    }
}