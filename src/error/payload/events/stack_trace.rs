use std::path::Path;

use backtrace::{Symbol, SymbolName};
use serde::Serialize;
use super::stack_trace_code::StackTraceCode;

#[cfg(feature = "optional-builders")]
use crate::common::builder::error::BuilderError;

#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StackTrace {
    pub file: String,
    pub line_number: i64,
    pub column_number: Option<i64>,
    pub method: String,
    pub in_project: Option<bool>,
    pub code: Option<StackTraceCode>,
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

#[cfg(feature = "optional-builders")]
impl StackTrace {
    pub fn builder() -> StackTraceBuilder {
        StackTraceBuilder::default()
    }
}

#[cfg(feature = "convenience-intos")]
impl Into<Vec<StackTrace>> for StackTrace {
    fn into(self) -> Vec<StackTrace> {
        [self].into()
    }
}

#[cfg(feature = "convenience-intos")]
impl Into<Option<Vec<StackTrace>>> for StackTrace {
    fn into(self) -> Option<Vec<StackTrace>> {
        Some([self].into())
    }
}

impl StackTrace {
    pub fn grab() -> Vec<StackTrace> {
        let mut frames: Vec<StackTrace> = Vec::new();
        backtrace::trace(|frame| {
            let instruction_pointer = frame.ip();

            backtrace::resolve_frame(frame, |symbol| {
                let mut stack_trace = StackTrace::from(symbol);
                stack_trace.frame_address = 
                    Some(format!("{:x?}", instruction_pointer as isize));

                frames.push(stack_trace);
            });

            true
        });

        frames
    }
}

/// Creates a StackTrace struct from a backtrace::Symbol struct. If the caller
/// wants to set values for anything not provided by the Symbol, he or she
/// will have to further process the frame.
impl From<&Symbol> for StackTrace {
    fn from(symbol: &Symbol) -> Self {
        StackTrace {
            file: symbol.filename().unwrap_or(
                Path::new("Unknown")
            ).to_string_lossy().to_string(),
            line_number: symbol.lineno().unwrap_or(0).into(),
            column_number: Some(symbol.colno().unwrap_or(0).into()),
            method: symbol.name().unwrap_or(
                SymbolName::new("Unknown".as_bytes())
            ).to_string(),
            in_project: None,
            code: None,
            frame_address: None,
            load_address: None,
            is_lr: None,
            is_pc: None,
            symbol_address: symbol.addr().map(|a| format!("{:x?}", a as isize)),
            macho_file: None,
            macho_load_address: None,
            macho_uuid: None,
            macho_vm_address: None,
            code_identifier: None,
        }
    }
}


#[cfg(feature = "optional-builders")]
#[derive(Default)]
pub struct StackTraceBuilder {
    pub file: Option<String>,
    pub line_number: Option<i64>,
    pub method: Option<String>,
    bs_event_stack_trace: StackTrace
}

#[cfg(feature = "optional-builders")]
impl StackTraceBuilder {
    pub fn set_file<'a>(&mut self, file_name: impl Into<Option<&'a str>>) -> &mut Self {
        self.file = file_name.into().map(|item| item.into());

        self
    }

    pub fn set_line_number(&mut self, line_number: impl Into<Option<i64>>) -> &mut Self {
        self.line_number = line_number.into();

        self
    }

    pub fn set_column_number(&mut self, column_number: impl Into<Option<i64>>)
    -> &mut Self {
        self.bs_event_stack_trace.column_number = column_number.into();

        self
    }

    pub fn set_method<'a>(&mut self, method: impl Into<Option<&'a str>>)
    -> &mut Self {
        self.method = method.into().map(|item| item.into());

        self
    }

    pub fn set_in_project(&mut self, in_project: impl Into<Option<bool>>)
    -> &mut Self {
        self.bs_event_stack_trace.in_project = in_project.into();

        self
    }

    pub fn set_code(&mut self, code: impl Into<Option<StackTraceCode>>)
    -> &mut Self {
        self.bs_event_stack_trace.code = code.into();

        self
    }

    pub fn set_frame_address<'a>(
        &mut self,
        frame_address: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.frame_address
            = frame_address.into().map(|item| item.into());

        self
    }

    pub fn set_load_address<'a>(
        &mut self,
        load_address: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.load_address
            = load_address.into().map(|item| item.into());

        self
    }

    pub fn set_is_lr(
        &mut self,
        is_lr: impl Into<Option<bool>>
    ) -> &mut Self {
        self.bs_event_stack_trace.is_lr = is_lr.into();

        self
    }

    pub fn set_is_pc(
        &mut self,
        is_pc: impl Into<Option<bool>>
    ) -> &mut Self {
        self.bs_event_stack_trace.is_pc = is_pc.into();

        self
    }

    pub fn set_symbol_address<'a>(
        &mut self,
        symbol_address: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.symbol_address
            = symbol_address.into().map(|item| item.into());

        self
    }

    pub fn set_macho_file<'a>(
        &mut self,
        macho_file: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.macho_file
            = macho_file.into().map(|item| item.into());

        self
    }

    pub fn set_macho_load_address<'a>(
        &mut self,
        macho_load_address: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.macho_load_address
            = macho_load_address.into().map(|item| item.into());

        self
    }

    pub fn set_macho_uuid<'a>(
        &mut self,
        macho_uuid: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.macho_uuid
            = macho_uuid.into().map(|item| item.into());

        self
    }

    pub fn set_macho_vm_address<'a>(
        &mut self,
        macho_vm_address: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.macho_vm_address
            = macho_vm_address.into().map(|item| item.into());

        self
    }

    pub fn set_code_identifier<'a>(
        &mut self,
        code_identifier: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.code_identifier
            = code_identifier.into().map(|item| item.into());

        self
    }

    pub fn build(&mut self) -> Result<StackTrace, BuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.file.is_none() {
            missing_fields.push("file".to_string());
        }
        if self.line_number.is_none() {
            missing_fields.push("line_number".to_string());
        }
        if self.method.is_none() {
            missing_fields.push("method".to_string());
        }
        
        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField{
                context: "StackTraceBuilder".to_string(),
                fields: missing_fields
            })
        } else {
            self.bs_event_stack_trace.file = self.file.clone().unwrap();
            self.bs_event_stack_trace.line_number = self.line_number.clone().unwrap();
            self.bs_event_stack_trace.method = self.method.clone().unwrap();
    
            Ok(self.bs_event_stack_trace.clone())
        }
    }
}

#[cfg(test)]
mod tests {
    #[cfg(feature = "convenience-intos")]
    mod test_convenience_intos {
        use crate::error::payload::events::stack_trace::StackTrace;

        #[test]
        fn test_stack_trace_into_vec_stack_trace() {
            let stack_trace = StackTrace::default();
            let vec_stack_trace: Vec<StackTrace> = stack_trace.clone().into();
    
            assert_eq!(vec_stack_trace, [stack_trace].to_vec());
        }
    }
    
    #[cfg(feature = "optional-builders")]
    mod test_optional_builders {
        use std::collections::HashMap;
        use crate::error::payload::events::{stack_trace::StackTrace, stack_trace_code::StackTraceCode};

        #[test]
        pub fn test_stack_trace_builder() {
            let mut test_code_map: HashMap<usize, String> = HashMap::new();
            test_code_map.insert(1, "Error".into());
            test_code_map.insert(2, "Another Error".to_string());

            let test_stack_trace_code: StackTraceCode
                = test_code_map.clone().into();

            let reference_stack_trace = StackTrace {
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

            let stack_trace = StackTrace::builder()
                .set_file(reference_stack_trace.file.as_str())
                .set_line_number(reference_stack_trace.line_number)
                .set_column_number(reference_stack_trace.column_number)
                .set_method(reference_stack_trace.method.as_str())
                .set_in_project(reference_stack_trace.in_project)
                .set_code(reference_stack_trace.code.clone())
                .set_frame_address(reference_stack_trace.frame_address.as_deref())
                .set_load_address(reference_stack_trace.load_address.as_deref())
                .set_is_lr(reference_stack_trace.is_lr)
                .set_is_pc(reference_stack_trace.is_pc)
                .set_symbol_address(reference_stack_trace.symbol_address.as_deref())
                .set_macho_file(reference_stack_trace.macho_file.as_deref())
                .set_macho_load_address(reference_stack_trace.macho_load_address.as_deref())
                .set_macho_uuid(reference_stack_trace.macho_uuid.as_deref())
                .set_macho_vm_address(reference_stack_trace.macho_vm_address.as_deref())
                .set_code_identifier(reference_stack_trace.code_identifier.as_deref())
                .build().unwrap();

            assert_eq!(reference_stack_trace, stack_trace);
        }
    }
}