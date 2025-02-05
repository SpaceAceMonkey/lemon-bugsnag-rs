use chrono::Timelike;
use reqwest::{Client, Response};
use url::Url;

use crate::{common::{error::Error, traits::client_trait_async::ClientTraitAsync}, session::payload::Payload};


#[derive(Debug)]
pub struct ReqwestSessionAsync {
    pub url: Url,
    pub client: Client,
    pub (crate) payload: Payload
}

impl ReqwestSessionAsync {
    pub fn payload(&self) -> Payload {
        self.payload.clone()
    }
}


#[async_trait::async_trait]
impl ClientTraitAsync for ReqwestSessionAsync {
    type Response = Response;
    type Error = Error;

    async fn send(&mut self) -> Result<self::Response, self::Error> {
        let mut time = chrono::Utc::now();
        time = time.with_second(0).unwrap_or(time);
        time = time.with_nanosecond(0).unwrap_or(time);

        let mut request_builder = self.client.post(
            self.url.clone()
        );
        request_builder = request_builder.header(
            "Bugsnag-Sent-At"
            , time.to_rfc3339_opts(
                chrono::SecondsFormat::Millis,
                true
            )
        );

        Ok(
            request_builder.json(&self.payload).send().await?
        )
    }
}

