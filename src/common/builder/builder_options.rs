use crate::common::client::client_type::ClientType;

/// Options struct common to all BugSnag client builders in this library.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct BuilderOptions {
    pub(crate) client_type: ClientType,
    pub(crate) scheme: Option<String>,
    pub(crate) url: Option<url::Url>,
    pub(crate) host: Option<String>,
    pub(crate) port: Option<u16>,
    pub(crate) endpoint: Option<String>,
    pub(crate) headers: Option<std::collections::HashMap<String, String>>,
}
