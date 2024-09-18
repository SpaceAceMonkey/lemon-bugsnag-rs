use serde::Serialize;

use crate::common::builder::error::BuilderError;

use super::{enums::runtime_type::RuntimeType, stack_trace::StackTrace};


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

#[cfg(feature = "optional-builders")]
impl Exception {
    pub fn builder() -> ExceptionBuilder {
        ExceptionBuilder::default()
    }
}

#[cfg(feature = "convenience-intos")]
impl Into<Vec<Exception>> for Exception {
    fn into(self) -> Vec<Exception> {
        [self].into()
    }
}

#[cfg(feature = "optional-builders")]
#[derive(Clone, Default)]
pub struct ExceptionBuilder {
    exception: Exception,
    error_class: Option<String>,
    stack_trace: Option<Vec<StackTrace>>
}

#[cfg(feature = "optional-builders")]
impl ExceptionBuilder {
    pub fn set_error_class<'a>(&mut self, error_class: impl Into<Option<&'a str>>) -> &mut Self {
        self.error_class = error_class.into().map(|item| item.into());

        self
    }

    pub fn set_message<'a>(&mut self, message: impl Into<Option<&'a str>>) -> &mut Self {
        self.exception.message = message.into().map(|item| item.into());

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

    pub fn set_runtime_type(&mut self, runtime_type: impl Into<Option<RuntimeType>>) -> &mut Self {
        self.exception.runtime_type = runtime_type.into();

        self
    }

    pub fn build(&mut self) -> Result<Exception, BuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.error_class.is_none() {
            missing_fields.push("error_class".to_string());
        }

        if self.stack_trace.is_none() {
            missing_fields.push("stack_trace".to_string());
        }

        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField{
                context: "ExceptionBuilder".to_string(),
                fields: missing_fields
            })
        } else {
            self.exception.error_class = self.error_class.clone().unwrap();
            self.exception.stack_trace = self.stack_trace.clone().unwrap();

            Ok(self.exception.clone())
        }
    }
}