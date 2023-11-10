use std::collections::HashMap;
use url::Url;

use crate::bs_client::bs_client_type::BsClientType;

#[derive(Clone, Debug)]
pub struct BsClientBuilderOptions {
    pub client_type: BsClientType,
    pub scheme: Option<String>,
    pub url: Option<Url>,
    pub host: Option<String>,
    pub port: Option<u16>,
    pub endpoint: Option<String>,
    pub headers: Option<HashMap<String, String>>
}