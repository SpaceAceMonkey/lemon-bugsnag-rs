use serde::Serialize;

use super::{
    app::App, device::Device, notifier::Notifier, session_counts::session_count::SessionCount,
    sessions::Session,
};

// TODO: User should not need access to the payload as we will handle that for
// them. However, the client is complaining this struct is more restrictive at
// this level, than in the client level.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Payload {
    pub notifier: Notifier,
    pub app: Option<App>,
    pub device: Option<Device>,
    pub sessions: Option<Vec<Session>>,
    pub session_counts: Option<Vec<SessionCount>>,
}
