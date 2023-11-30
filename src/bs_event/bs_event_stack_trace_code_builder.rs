use std::collections::HashMap;

use serde::{Serialize, Deserialize};

use crate::bs_error::bs_enum_builder_error::BsEnumBuilderError;

use super::bs_event_stack_trace_code::BsEventStackTraceCode;

#[derive(Debug)]
pub struct BsEventStackTraceCodeBuilder {
    pub(crate) code: HashMap<usize, String>
}

impl BsEventStackTraceCodeBuilder {
    pub fn add(&mut self, line_number: usize, code: String) -> &mut Self {
        self.code.insert(line_number, code);

        self
    }

    pub fn remove(&mut self, line_number: usize) -> &mut Self {
        self.code.remove(&line_number);

        self
    }

    pub fn build(&self) -> BsEventStackTraceCode {
        BsEventStackTraceCode {
            code: self.code.clone(),
        }
    }
}

#[cfg(test)]
pub fn test() {
}