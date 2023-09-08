use super::{bs_event_stack_trace::BsEventStackTrace, bs_event_stack_trace_code::BsEventStackTraceCode};

#[derive(Default)]
pub struct BsEventStackTraceBuilder {
    pub file: Option<String>,
    pub line_number: Option<i64>,
    pub method: Option<String>,

    bs_event_stack_trace: BsEventStackTrace
}

impl BsEventStackTraceBuilder {
    pub fn set_file(&mut self, file_name: impl Into<String>) -> &mut Self {
        self.file = Some(file_name.into());

        self
    }

    pub fn set_line_number(&mut self, line_number: impl Into<i64>) -> &mut Self {
        self.line_number = Some(line_number.into());

        self
    }

    pub fn set_column_number(&mut self, column_number: impl Into<i64>)
    -> &mut Self {
        self.bs_event_stack_trace.column_number = Some(column_number.into());

        self
    }

    pub fn set_method(&mut self, method: impl Into<String>)
    -> &mut Self {
        self.method = Some(method.into());

        self
    }

    pub fn set_in_project(&mut self, in_project: impl Into<bool>)
    -> &mut Self {
        self.bs_event_stack_trace.in_project = Some(in_project.into());

        self
    }

    pub fn set_code(&mut self, code: impl Into<BsEventStackTraceCode>)
    -> &mut Self {
        self.bs_event_stack_trace.code = Some(code.into());

        self
    }
}