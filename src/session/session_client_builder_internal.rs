use std::ops::{Deref, DerefMut};

use super::payload::{
    app::App, device::Device, notifier::Notifier, session_count::SessionCount, sessions::Session,
};
use crate::common::builder::client_builder_internal::ClientBuilderInternal;

/// Builder specific to the sessions API.
/// TODO: Adding optional fields like app & device here. Should we be?
#[derive(Clone, Debug)]
pub struct SessionClientBuilderInternal {
    pub(crate) builder_internal: ClientBuilderInternal,
    pub(crate) notifier: Option<Notifier>,
    pub(crate) app: Option<App>,
    pub(crate) device: Option<Device>,
    pub(crate) sessions: Option<Vec<Session>>,
    pub(crate) session_counts: Option<Vec<SessionCount>>,
}

impl SessionClientBuilderInternal {
    pub fn notifier(&self) -> Option<&Notifier> {
        self.notifier.as_ref()
    }

    pub fn set_notifier(&mut self, notifier: impl Into<Option<Notifier>>) -> &mut Self {
        self.notifier = notifier.into();

        self
    }

    pub fn app(&self) -> Option<&App> {
        self.app.as_ref()
    }

    pub fn set_app(&mut self, app: impl Into<Option<App>>) -> &mut Self {
        self.app = app.into();

        self
    }

    pub fn device(&self) -> Option<&Device> {
        self.device.as_ref()
    }

    pub fn set_device(&mut self, device: impl Into<Option<Device>>) -> &mut Self {
        self.device = device.into();

        self
    }

    pub fn sessions(&self) -> Option<&Vec<Session>> {
        self.sessions.as_ref()
    }

    pub fn set_sessions(&mut self, sessions: impl Into<Option<Vec<Session>>>) -> &mut Self {
        self.sessions = sessions.into();

        self
    }

    pub fn session_counts(&self) -> Option<&Vec<SessionCount>> {
        self.session_counts.as_ref()
    }

    pub fn set_session_counts(
        &mut self,
        session_counts: impl Into<Option<Vec<SessionCount>>>,
    ) -> &mut Self {
        self.session_counts = session_counts.into();

        self
    }

    pub fn add_session_count(&mut self, session_count: SessionCount) -> &mut Self {
        if self.session_counts.is_none() {
            self.session_counts = Some(Vec::new());
        }

        self.session_counts.as_mut().unwrap().push(session_count);

        self
    }
    
    /// Creates a valid session payload with backtrace from a minimal
    /// configuration
    /// TODO: Barebones implementation of a configure function. Can adding
    /// a single session here be a better idea?
    /// self.session = Session {...}
    pub fn configure(
        &mut self,
        api_key: impl Into<String>,
        name: impl Into<String>,
        version: impl Into<String>,
    ) -> &mut Self {
        let (name, version): (String, String) = (name.into(), version.into());

        self.api_key = Some(api_key.into());

        self.notifier = Some(Notifier {
            name: name.clone(),
            version: version.clone(),
            url: None,
        });

        self
    }
}

impl Deref for SessionClientBuilderInternal {
    type Target = ClientBuilderInternal;

    fn deref(&self) -> &Self::Target {
        &self.builder_internal
    }
}

impl DerefMut for SessionClientBuilderInternal {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.builder_internal
    }
}
