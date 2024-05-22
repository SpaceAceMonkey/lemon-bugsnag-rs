use serde::Serialize;

// Remove Session as it's no longer no needed. It's shared elsewhere.
// Once removed from shared code, this can be removed safely.
#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub started_at: String
}