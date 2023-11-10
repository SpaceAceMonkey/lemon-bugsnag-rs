use serde::Serialize;

#[derive(Clone, Serialize)]
pub struct BsEventErrorSessionEvent {
    pub handled: i64,
    pub unhandled: i64
}