use crate::bs_error::bs_enum_builder_error::BsEnumBuilderError;

use super::{bs_event_stack_trace::BsEventStackTrace, bs_event_stack_trace_code::BsEventStackTraceCode, bs_event_error_builder::BsEventErrorBuilder};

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

    pub fn build(&mut self) -> Result<BsEventStackTrace, BsEnumBuilderError> {
        // ToDo: See notes on BsNotifierDependenciesBuilder build() function.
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
            Err(BsEnumBuilderError::MissingField(missing_fields))
        } else {
            self.bs_event_stack_trace.file = self.file.clone().unwrap();
            self.bs_event_stack_trace.line_number = self.line_number.clone().unwrap();
            self.bs_event_stack_trace.method = self.method.clone().unwrap();
    
            Ok(self.bs_event_stack_trace.clone())
        }
    }
}