use std::collections::HashMap;

use super::bs_event_error_request::BsEventErrorRequest;

#[derive(Default)]
pub struct BsEventErrorRequestBuilder {
    request: BsEventErrorRequest
}

impl BsEventErrorRequestBuilder {
    pub fn set_client_ip(
        &mut self,
        client_ip: impl Into<String>
    ) -> &mut Self {
        self.request.client_ip = Some(client_ip.into());

        self
    }
    
    pub fn set_headers(
        &mut self,
        headers: HashMap<String, String>
    ) -> &mut Self {
        self.request.headers = Some(headers.into());

        self
    }

    pub fn set_http_method(
        &mut self,
        http_method: impl Into<String>
    ) -> &mut Self {
        self.request.http_method = Some(http_method.into());

        self
    }

    pub fn set_url(
        &mut self,
        url: impl Into<String>
    ) -> &mut Self {
        self.request.url = Some(url.into());

        self
    }

    pub fn set_referer(
        &mut self,
        referer: impl Into<String>
    ) -> &mut Self {
        self.request.referer = Some(referer.into());

        self
    }

    pub fn build(&self) -> BsEventErrorRequest {
        self.request.clone()
    }
}