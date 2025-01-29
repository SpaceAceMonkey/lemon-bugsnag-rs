use std::path::Path;

use backtrace::{Symbol, SymbolName};
use serde::Serialize;
use super::stack_trace_code::StackTraceCode;

#[cfg(feature = "optional-builders")]
use crate::common::builder::error::BuilderError;

/// Structure containing information about a single frame
/// from a stack trace.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
/// 
/// let stack_trace = StackTrace {
///     file: "/path/to/a/file".to_string(),
///     line_number: 128,
///     method: "method_name()".to_string(),
///     ..StackTrace::default()
/// };
/// ```
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StackTrace {
    /// The file where the code that generated the stack frame lives.
    pub file: String,
    /// The line number in the file corresponding to the stack frame.
    pub line_number: i64,
    /// The column of the line where this stack frame originated.
    pub column_number: Option<i64>,
    /// The name of the method from which this stack frame originates.
    pub method: String,
    /// Is this file part of your own project?
    pub in_project: Option<bool>,
    /// Up to three lines of code surrounding the line that generated
    /// this stack frame.
    pub code: Option<StackTraceCode>,
    /// The runtime memory address of the instruction being executed,
    /// or the address to which control will return after the current
    /// function or subroutine ends.
    pub frame_address: Option<String>,
    /// The memory address of the binary.
    pub load_address: Option<String>,
    // It seems like is_lr and is_pc should be mutually exclusive the way
    // some other conflicting fields are in other structs, where BugSnag
    // will not record the payload if both are set. However, BugSnag
    // doesn't seem to care if both is_lr and is_pc are set to true.
    // Can the program counter and the link register be the same thing?
    // Is true/true a valid configuration, here?
    // ToDo: Investigate the above.
    /// True if [Self::frame_address] corresponds to the link register.
    pub is_lr: Option<bool>,
    /// True if [Self::frame_address] corresponds to the program counter.
    pub is_pc: Option<bool>,
    /// The run time memory address of the symbol that most closely matches
    /// [Self::frame_address].
    pub symbol_address: Option<String>,
    /// The full path of the Mach-O binary (iOS/macOS/tvOS only).
    pub macho_file: Option<String>,
    /// The address in memory where the Mach-O binary has been loaded at run time.
    pub macho_load_address: Option<String>,
    /// A UUID which identifies the Mach-O binary (iOS/macOS/tvOS only).
    pub macho_uuid: Option<String>,
    /// The memory address assigned to the Mach-O binary by the linker at build
    /// time (iOS/macOS/tvOS only).
    #[serde(rename(serialize = "machoVMAddress"))]
    pub macho_vm_address: Option<String>,
    /// The ID of the executable or library that this frame belongs to.
    pub code_identifier: Option<String>
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl StackTrace {
    /// Returns a [StackTraceBuilder] for configuring and building
    /// a [StackTrace] struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// ```
    pub fn builder() -> StackTraceBuilder {
        StackTraceBuilder::default()
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "convenience-intos")))]
#[cfg(feature = "convenience-intos")]
impl Into<Vec<StackTrace>> for StackTrace {
    fn into(self) -> Vec<StackTrace> {
        [self].into()
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "convenience-intos")))]
#[cfg(feature = "convenience-intos")]
impl Into<Option<Vec<StackTrace>>> for StackTrace {
    fn into(self) -> Option<Vec<StackTrace>> {
        Some([self].into())
    }
}

impl StackTrace {
    /// Fetch the current frame stack and return as a
    /// vector of [StackTrace]s.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let frames = StackTrace::grab();
    /// ```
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


/// Builder for configuring and generating [StackTrace] structs.
/// 
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
/// 
/// let mut sb = StackTrace::builder();
/// sb.set_file("/path/to/source/file.rs")
///     .set_line_number(13)
///     .set_column_number(37);
/// // Set other fields as desired.
/// // ...
/// 
/// let stack_trace = sb.build();
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
#[derive(Default)]
pub struct StackTraceBuilder {
    /// The full path to the file associated with this stack frame.
    file: Option<String>,
    /// The line number associated with this stack frame.
    line_number: Option<i64>,
    /// The function of method name associated with this stack frame.
    method: Option<String>,
    /// StackTrace used by the builder internally.
    bs_event_stack_trace: StackTrace
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl StackTraceBuilder {
    /// Set the [file location](StackTrace::file) corresponding to
    /// this stack frame.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_file("/path/to/source/file.ext");
    /// ```
    pub fn set_file<'a>(&mut self, file_name: impl Into<Option<&'a str>>) -> &mut Self {
        self.file = file_name.into().map(|item| item.into());

        self
    }

    /// Set the [line number](StackTrace::line_number) of the code related to
    /// this stack frame.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_line_number(42);
    /// ```
    pub fn set_line_number(&mut self, line_number: impl Into<Option<i64>>) -> &mut Self {
        self.line_number = line_number.into();

        self
    }

    /// Set the [column number](StackTrace::column_number) for the line of
    /// code related to this stack frame.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_column_number(24);
    /// ```
    pub fn set_column_number(&mut self, column_number: impl Into<Option<i64>>)
    -> &mut Self {
        self.bs_event_stack_trace.column_number = column_number.into();

        self
    }

    /// Set the [method name](StackTrace::method) where the code related
    /// to this stack frame lives.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_method("troublesome_function()");
    /// ```
    pub fn set_method<'a>(&mut self, method: impl Into<Option<&'a str>>)
    -> &mut Self {
        self.method = method.into().map(|item| item.into());

        self
    }

    /// Set whether the [file](StackTrace::file) related to this stack frame
    /// is part of your own code or project.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_in_project(true);
    /// ```
    pub fn set_in_project(&mut self, in_project: impl Into<Option<bool>>)
    -> &mut Self {
        self.bs_event_stack_trace.in_project = in_project.into();

        self
    }

    /// Set information about the [code](StackTrace::code) surrounding the
    /// [line](StackTrace::line_number) from which this stack trace originates.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace_code::StackTraceCode;
    /// 
    /// let mut sb = StackTrace::builder();
    /// 
    /// sb.set_code(
    ///     StackTraceCode::from(
    ///         &[(2usize, "A few lines of code"),
    ///         (3usize, "that precede the line"),
    ///         (4usize, "that triggered the stack trace")][..]
    ///     )
    /// );
    /// ```
    pub fn set_code(&mut self, code: impl Into<Option<StackTraceCode>>)
    -> &mut Self {
        self.bs_event_stack_trace.code = code.into();

        self
    }

    /// Set the [frame address](StackTrace::frame_address) for this stack
    /// frame.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_frame_address("0x4FACB426CCCCD008");
    /// ```
    pub fn set_frame_address<'a>(
        &mut self,
        frame_address: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.frame_address
            = frame_address.into().map(|item| item.into());

        self
    }

    /// Set the [load address](StackTrace::load_address) of this stack frame.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_load_address("0x0000000200000002");
    /// ```
    pub fn set_load_address<'a>(
        &mut self,
        load_address: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.load_address
            = load_address.into().map(|item| item.into());

        self
    }

    /// Is the [memory address](StackTrace::frame_address) of this stack
    /// frame stored in the link register?
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_is_lr(true);
    /// ```
    pub fn set_is_lr(
        &mut self,
        is_lr: impl Into<Option<bool>>
    ) -> &mut Self {
        self.bs_event_stack_trace.is_lr = is_lr.into();

        self
    }

    /// Is the [memory address](StackTrace::frame_address) of this stack
    /// frame stored in the program counter?
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_is_pc(true);
    /// ```
    pub fn set_is_pc(
        &mut self,
        is_pc: impl Into<Option<bool>>
    ) -> &mut Self {
        self.bs_event_stack_trace.is_pc = is_pc.into();

        self
    }

    /// Set the [symbol address](StackTrace::symbol_address) of the symbol
    /// most closely related to this stack frame.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_symbol_address("0x20ABCD088664DBAA");
    /// ```
    pub fn set_symbol_address<'a>(
        &mut self,
        symbol_address: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.symbol_address
            = symbol_address.into().map(|item| item.into());

        self
    }

    /// Set the [macho_file](StackTrace::macho_file).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_macho_file("/path/to/the/mach-o/binary");
    /// ```
    pub fn set_macho_file<'a>(
        &mut self,
        macho_file: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.macho_file
            = macho_file.into().map(|item| item.into());

        self
    }

    /// Set the [macho load address](StackTrace::macho_load_address).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_macho_load_address("0x1010101010101010");
    /// ```
    pub fn set_macho_load_address<'a>(
        &mut self,
        macho_load_address: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.macho_load_address
            = macho_load_address.into().map(|item| item.into());

        self
    }
    /// Set the [macho UUID](StackTrace::macho_uuid).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_macho_uuid("019475bb-2e9d-7833-a173-627d847924e2");
    /// ```
    pub fn set_macho_uuid<'a>(
        &mut self,
        macho_uuid: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.macho_uuid
            = macho_uuid.into().map(|item| item.into());

        self
    }

    /// Set the [macho_vm_address](StackTrace::macho_vm_address).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_macho_vm_address("0x65426542ABCDDCBA");
    /// ```
    pub fn set_macho_vm_address<'a>(
        &mut self,
        macho_vm_address: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.macho_vm_address
            = macho_vm_address.into().map(|item| item.into());

        self
    }

    /// Set the [code identifier](StackTrace::code_identifier) of the
    /// executable or library this stack frame relates to.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_code_identifier("019475bd-ae55-7802-87d5-adbbafad9f06");
    /// ```
    pub fn set_code_identifier<'a>(
        &mut self,
        code_identifier: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.bs_event_stack_trace.code_identifier
            = code_identifier.into().map(|item| item.into());

        self
    }

    /// Use this builder to generate a [StackTrace] struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::stack_trace::StackTrace;
    /// 
    /// let mut sb = StackTrace::builder();
    /// sb.set_file("/path/to/relevant/file")
    ///     .set_line_number(42)
    ///     .set_method("some_method()");
    /// // Set other options as desired.
    /// sb.set_code_identifier("019475bd-ae55-73a6-b4a1-1cd336054934");
    /// // ...
    /// 
    /// // In "real" code, you'll want to handle the error case for
    /// // build().
    /// let stack_trace = sb.build().unwrap();
    /// ```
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
            test_code_map.insert(1, "A line of code from before the line where the stack trace was triggered.".into());
            test_code_map.insert(2, "Another line from the code above where the stack trace was triggered.".to_string());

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