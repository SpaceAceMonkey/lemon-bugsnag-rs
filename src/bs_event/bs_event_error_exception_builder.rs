use crate::bs_error::bs_enum_builder_error::BsEnumBuilderError;

use super::{bs_event_stack_trace::BsEventStackTrace, bs_enum_event_runtime_type::BsEnumEventRuntimeType, bs_event_error_exception::BsEventErrorException};

#[derive(Clone, Default)]
pub struct BsEventErrorExceptionBuilder {
    exception: BsEventErrorException,
    pub error_class: Option<String>,
    pub stack_traces: Option<Vec<BsEventStackTrace>>
}

impl BsEventErrorExceptionBuilder {
    pub fn set_error_class(&mut self, error_class: String) -> &mut Self {
        self.error_class = Some(error_class);

        self
    }

    pub fn set_message(&mut self, message: String) -> &mut Self {
        self.exception.message = Some(message);

        self
    }

    pub fn set_stack_trace(&mut self, stack_traces: Vec<BsEventStackTrace>) -> &mut Self {
        self.stack_traces = Some(stack_traces);

        self
    }

    pub fn set_runtime_type(&mut self, runtime_type: BsEnumEventRuntimeType) -> &mut Self {
        self.exception.runtime_type = Some(runtime_type);

        self
    }

    // ToDo: Change other builders to use non-consuming build() functions?
    pub fn build(&mut self) -> Result<BsEventErrorException, BsEnumBuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.error_class.is_none() {
            missing_fields.push("error_class".into());
        }

        if self.stack_traces.is_none() {
            missing_fields.push("stacK_trace".into());
        }

        if missing_fields.len() > 0 {
            Err(BsEnumBuilderError::MissingField(missing_fields))
        } else {
            self.exception.error_class = self.error_class.clone().unwrap();
            self.exception.stack_traces = self.stack_traces.clone().unwrap();

            Ok(self.exception.clone())
        }
    }
}