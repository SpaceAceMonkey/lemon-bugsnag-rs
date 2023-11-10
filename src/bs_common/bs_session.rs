use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct BsSession {
    pub id: String,
    // ToDo: Make this into a datetime object of some type?
    pub started_at: String
}