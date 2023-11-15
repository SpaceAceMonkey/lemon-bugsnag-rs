use serde::Serialize;

use super::{bs_event_stack_trace_code::BsEventStackTraceCode, bs_event_stack_trace_builder::BsEventStackTraceBuilder};

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BsEventStackTrace {
    pub file: String,
    // Is there a scenario where the user might want this number to
    // be negative? I can't think of any offhand, but it doesn't
    // seem impossible.
    // ToDo: Make this an unsigned integer type?
    pub line_number: i64,
    pub column_number: Option<i64>,
    pub method: String,
    pub in_project: Option<bool>,
    pub code: Option<BsEventStackTraceCode>,
    pub frame_address: Option<String>,
    pub load_address: Option<String>,
    pub is_lr: Option<bool>,
    pub is_pc: Option<bool>,
    pub symbol_address: Option<String>,
    pub macho_file: Option<String>,
    pub macho_load_address: Option<String>,
    pub macho_uuid: Option<String>,
    #[serde(rename(serialize = "machoVMAddress"))]
    pub macho_vm_address: Option<String>,
    pub code_identifier: Option<String>
}

impl BsEventStackTrace {
    pub fn builder() -> BsEventStackTraceBuilder {
        BsEventStackTraceBuilder::default()
    }
}

impl Into<Vec<BsEventStackTrace>> for BsEventStackTrace {
    fn into(self) -> Vec<BsEventStackTrace> {
        [self].into()
    }
}