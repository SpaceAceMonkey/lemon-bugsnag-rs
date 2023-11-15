use std::collections::HashMap;

use serde::Serialize;

use super::bs_event_error_request_builder::BsEventErrorRequestBuilder;

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BsEventErrorRequest {
    pub client_ip: Option<String>,
    // ToDo: Auto-fill this from the headers set in the BsClientBuilderOptions
    // struct on the client builder? Maybe provide a .auto_headers() function
    // that will do that if the user wishes it?
    pub headers: Option<HashMap<String, String>>,
    pub http_method: Option<String>,
    pub url: Option<String>,
    pub referer: Option<String>
}

impl BsEventErrorRequest {
    pub fn build() -> BsEventErrorRequestBuilder {
        BsEventErrorRequestBuilder::default()
    }
}