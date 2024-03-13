use serde::Serialize;

use crate::{event::{stack_trace::StackTrace, enums::runtime_type::RuntimeType}, error::BuilderError};


#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Exception {
    pub error_class: String,
    pub message: Option<String>,
    #[serde(rename = "stacktrace")]
    pub stack_trace: Vec<StackTrace>,
    #[serde(rename(serialize = "type"))]
    pub runtime_type: Option<RuntimeType>
}

impl Exception {
    pub fn builder() -> ExceptionBuilder {
        ExceptionBuilder::default()
    }
}

impl Into<Vec<Exception>> for Exception {
    fn into(self) -> Vec<Exception> {
        [self].into()
    }
}

#[derive(Clone, Default)]
pub struct ExceptionBuilder {
    exception: Exception,
    error_class: Option<String>,
    stack_trace: Option<Vec<StackTrace>>
}

impl ExceptionBuilder {
    pub fn set_error_class(&mut self, error_class: impl Into<String>) -> &mut Self {
        self.error_class = Some(error_class.into());

        self
    }

    pub fn set_message(&mut self, message: impl Into<String>) -> &mut Self {
        self.exception.message = Some(message.into());

        self
    }

    pub fn set_stack_trace(&mut self, stack_trace: impl Into<Vec<StackTrace>>) -> &mut Self {
        self.stack_trace = Some(stack_trace.into());

        self
    }

    /// Append one or more StackTrace structs to the current vector of
    /// StackTraces.
    pub fn push_stack_trace(&mut self, stack_trace: impl Into<Vec<StackTrace>>) -> &mut Self {
        self.prep_stack_trace();

        self.stack_trace.as_mut().unwrap().extend(stack_trace.into());

        self
    }

    fn prep_stack_trace(&mut self) -> &mut Self {
        if self.stack_trace.is_none() {
            self.stack_trace = Some(Vec::new());
        }

        self
    }

    pub fn set_runtime_type(&mut self, runtime_type: RuntimeType) -> &mut Self {
        self.exception.runtime_type = Some(runtime_type);

        self
    }

    // ToDo: Change other builders to use non-consuming build() functions?
    pub fn build(&mut self) -> Result<Exception, BuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.error_class.is_none() {
            missing_fields.push("error_class".into());
        }

        if self.stack_trace.is_none() {
            missing_fields.push("stack_trace".into());
        }

        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField("ExceptionBuilder", missing_fields))
        } else {
            self.exception.error_class = self.error_class.clone().unwrap();
            self.exception.stack_trace = self.stack_trace.clone().unwrap();

            Ok(self.exception.clone())
        }
    }
}