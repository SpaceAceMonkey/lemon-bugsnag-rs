use super::{bs_event_stack_trace::BsEventStackTrace, bs_enum_event_runtime_type::BsEnumEventRuntimeType, bs_event_thread::BsEventThread};

#[derive(Default)]
pub struct BsEventThreadBuilder {
    thread: BsEventThread
}

impl BsEventThreadBuilder {
    pub fn set_id(&mut self, id: impl Into<String>) -> &mut Self {
        self.thread.id = Some(id.into());

        self
    }

    pub fn set_name(&mut self, name: impl Into<String>) -> &mut Self {
        self.thread.name = Some(name.into());

        self
    }

    pub fn set_error_reporting_thread(
        &mut self,
        error_reporting_thread: bool
    ) -> &mut Self {
        self.thread.error_reporting_thread = Some(error_reporting_thread);

        self
    }

    pub fn set_stack_trace(
        &mut self,
        stack_trace: impl Into<Vec<BsEventStackTrace>>
    ) -> &mut Self {
        self.thread.stack_trace = Some(stack_trace.into());

        self
    }

    pub fn set_state(&mut self, state: impl Into<String>) -> &mut Self {
        self.thread.state = Some(state.into());

        self
    }

    pub fn set_runtime_type(
        &mut self,
        runtime_type: BsEnumEventRuntimeType
    ) -> &mut Self {
        self.thread.runtime_type = Some(runtime_type.into());

        self
    }

    pub fn build(&self) -> BsEventThread {
        self.thread.clone()
    }
}