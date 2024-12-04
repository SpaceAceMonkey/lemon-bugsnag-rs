use serde::Serialize;

#[cfg(feature = "optional-builders")]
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

#[cfg(test)]
mod test {
    #[cfg(feature = "convenience-intos")]
    mod test_convenience_intos {
        use crate::error::payload::events::exception::Exception;
        
        #[test]
        pub fn test_exception_into_vec_exception() {
            let test_exception = Exception {
                error_class: "Error Class".to_string(),
                message: "Message".to_string().into(),
                stack_trace: Vec::new(),
                runtime_type: None
            };

            let vec_exception: Vec<Exception> = test_exception.clone().into();

            assert_eq!(vec![test_exception], vec_exception);
        }
    }

    #[cfg(feature = "optional-builders")]
    mod test_optional_builders {
        use std::collections::HashMap;
        use crate::error::payload::events::{enums::runtime_type::RuntimeType, exception::Exception, stack_trace::StackTrace, stack_trace_code::StackTraceCode};

        #[test]
        pub fn test_event_exceptions() {
            let mut test_code_map: HashMap<usize, String> = HashMap::new();
            test_code_map.insert(1, "Error".into());
            test_code_map.insert(2, "Another Error".to_string());
    
            let test_stack_trace_code: StackTraceCode
                = test_code_map.clone().into();
            
            let test_stack_trace = StackTrace {
                file: "Filename".to_string(),
                line_number: 12,
                column_number: 24.into(),
                method: "Function".to_string(),
                in_project: true.into(),
                code: test_stack_trace_code.clone().into(),
                frame_address: "Frame Address".to_string().into(),
                load_address: "Load Address".to_string().into(),
                is_lr: true.into(),
                is_pc: false.into(),
                symbol_address: "Symbol Address".to_string().into(),
                macho_file: "Macho File".to_string().into(),
                macho_load_address: "Macho Load Address".to_string().into(),
                macho_uuid: "Macho UUID".to_string().into(),
                macho_vm_address: "Macho VM Adress".to_string().into(),
                code_identifier: "Code Identifier".to_string().into(),
            };
            
            let test_exception = Exception {
                error_class: "Error Class".to_string(),
                message: "Message".to_string().into(),
                stack_trace: vec![test_stack_trace],
                runtime_type: RuntimeType::BrowserJs.into()
            };
    
            let exception = Exception::builder()
                .set_error_class(test_exception.error_class.as_str())
                .set_message(test_exception.message.as_deref())
                .set_stack_trace(test_exception.stack_trace.clone())
                .set_runtime_type(test_exception.runtime_type.clone())
                .build().unwrap();
    
            assert_eq!(test_exception, exception);
        }
    }
}