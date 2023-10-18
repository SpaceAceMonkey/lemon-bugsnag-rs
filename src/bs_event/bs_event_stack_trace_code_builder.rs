use std::collections::HashMap;

use serde::{Serialize, Deserialize};

use crate::bs_error::bs_enum_builder_error::BsEnumBuilderError;

use super::bs_event_stack_trace_code::BsEventStackTraceCode;

#[derive(Serialize, Deserialize, Default, Debug)]
pub struct BsEventStackTraceCodeBuilder {
    code: BsEventStackTraceCode
}

impl BsEventStackTraceCodeBuilder {
    // BugSnag allows the user to document the line number and code from up to
    // three lines of code on either side of the line that caused the
    // exception. Here, b1() allows you to set the first line number and
    // string of code from before the exception, a3() allows you to set the    
    // third line number and string after the exception, and so on.
    // Although it is not enforced, the intended order of these additional code
    // lines is as follows:
    // b3: code
    // b2: code
    // b1: code
    // Source line where the exception occurred
    // a1: code
    // a2: code
    // a3: code
    // ToDo: Does this match the order that BugSnag expects? The documentation
    // on this is unclear.
    pub fn set_b1(&mut self, line_number: usize, code: String) -> &Self {
        self.code.lines_before[0] = Some((line_number, code));

        self
    }

    pub fn set_b2(&mut self, line_number: usize, code: String) -> &Self {
        self.code.lines_before[1] = Some((line_number, code));

        self
    }

    pub fn set_b3(&mut self, line_number: usize, code: String) -> &Self {
        self.code.lines_before[2] = Some((line_number, code));

        self
    }

    pub fn set_a1(&mut self, line_number: usize, code: String) -> &Self {
        self.code.lines_after[0] = Some((line_number, code));

        self
    }

    pub fn set_a2(&mut self, line_number: usize, code: String) -> &Self {
        self.code.lines_after[1] = Some((line_number, code));

        self
    }

    pub fn set_a3(&mut self, line_number: usize, code: String) -> &Self {
        self.code.lines_after[2] = Some((line_number, code));

        self
    }

    pub fn build(self) -> BsEventStackTraceCode {
        self.code
    }
}

// Where I left off: I added builders for notifier, and notifier dependencies.
// Created a BsEventStackTraceCodeBuilder (this file), and moved a1-b3
// functions out of BsEventStackTraceCode and into this file. See code, above.
// Next steps: Finish this builder, possibly renaming the functions, above,
// to match the set_xx() pattern the other builders use for their setter
// function names. After that, back up one level to the stack trace field on
// the exceptions struct, and finish the BsEventStackTraceBuilder.