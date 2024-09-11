use ureq::AgentBuilder;
use crate::session::session_client_builder_internal::SessionClientBuilderInternal;

use super::blocking::ClientBuilderUreqSessionSync;

/// Adds a `ureq` function` to [SessionClientBuilderInternal] which will reutn
/// an instance of [ClientBuilderUreqSessionSync].
/// 
/// # Important methods
/// 
/// * `ureq()` - Returns a [ClientBuilderUreqSessionSync] which can be used to
///     configure a [crate::session::ureq::client::blocking::UreqSessionSync].
impl SessionClientBuilderInternal {
    pub fn ureq(self) -> ClientBuilderUreqSessionSync {
        ClientBuilderUreqSessionSync {
            client_builder: AgentBuilder::new(),
            options: self.options.clone(),
            api_key: self.api_key.clone(),
            payload_version: self.payload_version_override.clone().unwrap_or(
                self.payload_version.clone()
            ),
            notifier: self.notifier.clone(),
            app: self.app.clone(),
            device: self.device.clone(),
            sessions: self.sessions.clone(),
            session_counts: self.session_counts.and_then(|session_counts| {
                Some(session_counts.values().cloned().collect())
            }),
        }
    }
}
