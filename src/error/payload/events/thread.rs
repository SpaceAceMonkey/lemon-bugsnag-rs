use serde::Serialize;

use super::{stack_trace::StackTrace, enums::runtime_type::RuntimeType};

#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Thread {
    pub id: Option<String>,
    pub name: Option<String>,
    pub error_reporting_thread: Option<bool>,
    pub stack_trace: Option<Vec<StackTrace>>,
    pub state: Option<String>,
    #[serde(rename(serialize = "type"))]
    pub runtime_type: Option<RuntimeType>
}

#[cfg(feature = "optional-builders")]
impl Thread {
    pub fn builder() -> ThreadBuilder {
        ThreadBuilder::default()
    }
}

#[cfg(feature = "convenience-intos")]
impl Into<Vec<Thread>> for Thread {
    fn into(self) -> Vec<Thread> {
        [self].into()
    }
}

#[cfg(feature = "optional-builders")]
#[derive(Default)]
pub struct ThreadBuilder {
    thread: Thread
}

#[cfg(feature = "optional-builders")]
impl ThreadBuilder {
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
        stack_trace: impl Into<Vec<StackTrace>>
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
        runtime_type: RuntimeType
    ) -> &mut Self {
        self.thread.runtime_type = Some(runtime_type.into());

        self
    }

    pub fn build(&self) -> Thread {
        self.thread.clone()
    }
}