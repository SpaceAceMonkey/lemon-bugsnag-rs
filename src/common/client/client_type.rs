#![warn(missing_docs)]
/// Used to distinguish between Error and Sessions API clients.
/// # Example
/// ```
/// use lemon_bugsnag_rs::common::client::client_type::ClientType;
/// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
/// let builder = ClientBuilder::error();
/// match builder.client_type() {
///     ClientType::Error => {
///         // Great, just what we expected.
///         // { ... Code goes here ...}
///         # assert!(true);
///     },
///     ClientType::Session => {
///         // Uhoh. This is not the client type we expected. Session clients
///         // come from CientBuilder::session().
///         # assert!(false, "Wrong client type in ClientType doc test");
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClientType {
    /// Reports to the BugSnag error-reporting Api.
    Error,
    /// Reports to the BugSnag sessions API.
    Session,
}
