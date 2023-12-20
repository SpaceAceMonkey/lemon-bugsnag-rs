use std::collections::HashMap;

use serde::Serialize;


#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    pub client_ip: Option<String>,
    // ToDo: Auto-fill this from the headers set in the BuilderOptions
    // struct on the client builder? Maybe provide a .auto_headers() function
    // that will do that if the user wishes it?
    pub headers: Option<HashMap<String, String>>,
    pub http_method: Option<String>,
    pub url: Option<String>,
    pub referer: Option<String>
}

impl Request {
    pub fn build() -> RequestBuilder {
        RequestBuilder::default()
    }
}

#[derive(Default)]
pub struct RequestBuilder {
    request: Request
}

impl RequestBuilder {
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

    pub fn build(&self) -> Request {
        self.request.clone()
    }
}