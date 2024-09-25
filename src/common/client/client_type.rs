/// Enum used to distinguish between BugSnag client types.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClientType {
    /// Reports to the BugSnag error-reporting Api.
    Error,
    /// Reports to the BugSnag sessions API.
    Session
}

