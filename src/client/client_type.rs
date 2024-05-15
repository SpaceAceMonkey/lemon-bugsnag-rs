/// Enum used to distinguish between BugSnag client types.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClientType {
    Error,
    Session
}

