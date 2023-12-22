use std::{collections::HashMap, path::Path};

use backtrace::{Symbol, SymbolName};
use serde::{Serialize, de::IntoDeserializer};

use crate::error::BuilderError;

use super::{stack_trace_code::StackTraceCode};

#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StackTrace {
    pub file: String,
    // Is there a scenario where the user might want this number to
    // be negative? I can't think of any offhand, but it doesn't
    // seem impossible.
    // ToDo: Make this an unsigned integer type?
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

impl StackTrace {
    pub fn builder() -> StackTraceBuilder {
        StackTraceBuilder::default()
    }
}

impl Into<Vec<StackTrace>> for StackTrace {
    fn into(self) -> Vec<StackTrace> {
        [self].into()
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



#[derive(Default)]
pub struct StackTraceBuilder {
    pub file: Option<String>,
    pub line_number: Option<i64>,
    pub method: Option<String>,
    bs_event_stack_trace: StackTrace
}

impl StackTraceBuilder {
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

    pub fn set_code(&mut self, code: impl Into<StackTraceCode>)
    -> &mut Self {
        self.bs_event_stack_trace.code = Some(code.into());

        self
    }

    pub fn set_frame_address(
        &mut self,
        frame_address: impl Into<String>
    ) -> &mut Self {
        self.bs_event_stack_trace.frame_address = Some(frame_address.into());

        self
    }

    pub fn set_load_address(
        &mut self,
        load_address: impl Into<String>
    ) -> &mut Self {
        self.bs_event_stack_trace.load_address = Some(load_address.into());

        self
    }

    pub fn set_is_lr(
        &mut self,
        is_lr: bool
    ) -> &mut Self {
        self.bs_event_stack_trace.is_lr = Some(is_lr);

        self
    }

    pub fn set_is_pc(
        &mut self,
        is_pc: bool
    ) -> &mut Self {
        self.bs_event_stack_trace.is_pc = Some(is_pc);

        self
    }

    pub fn set_symbol_address(
        &mut self,
        symbol_address: impl Into<String>
    ) -> &mut Self {
        self.bs_event_stack_trace.symbol_address = Some(symbol_address.into());

        self
    }

    pub fn set_macho_file(
        &mut self,
        macho_file: impl Into<String>
    ) -> &mut Self {
        self.bs_event_stack_trace.macho_file = Some(macho_file.into());

        self
    }

    pub fn set_macho_load_address(
        &mut self,
        macho_load_address: impl Into<String>
    ) -> &mut Self {
        self.bs_event_stack_trace.macho_load_address = Some(macho_load_address.into());

        self
    }

    pub fn set_macho_uuid(
        &mut self,
        macho_uuid: impl Into<String>
    ) -> &mut Self {
        self.bs_event_stack_trace.macho_uuid = Some(macho_uuid.into());

        self
    }

    pub fn set_macho_vm_address(
        &mut self,
        macho_vm_address: impl Into<String>
    ) -> &mut Self {
        self.bs_event_stack_trace.macho_vm_address = Some(macho_vm_address.into());

        self
    }

    pub fn set_code_identifier(
        &mut self,
        code_identifier: impl Into<String>
    ) -> &mut Self {
        self.bs_event_stack_trace.code_identifier = Some(code_identifier.into());

        self
    }

    pub fn build(&mut self) -> Result<StackTrace, BuilderError> {
        // ToDo: See notes on NotifierDependenciesBuilder build() function.
        let mut missing_fields: Vec<String> = Vec::new();

        if self.file.is_none() {
            missing_fields.push("file".into());
        }
        if self.line_number.is_none() {
            missing_fields.push("line_number".into());
        }
        if self.method.is_none() {
            missing_fields.push("method".into());
        }
        
        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField(missing_fields))
        } else {
            self.bs_event_stack_trace.file = self.file.clone().unwrap();
            self.bs_event_stack_trace.line_number = self.line_number.clone().unwrap();
            self.bs_event_stack_trace.method = self.method.clone().unwrap();
    
            Ok(self.bs_event_stack_trace.clone())
        }
    }
}

#[cfg(test)]
pub fn test() {
}