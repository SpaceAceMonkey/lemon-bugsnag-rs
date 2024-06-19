use reqwest::{header::{HeaderMap, HeaderName, HeaderValue}, ClientBuilder};

use crate::{common::{builder::{builder_options::BuilderOptions, error::BuilderError}, cobbler::Cobbler, error::Error, traits::backend_builder::BackendBuilderTrait}, session::{payload::{app::App, device::Device, notifier::Notifier, session_count::SessionCount, sessions::Session, Payload}, reqwest::client::non_blocking::ReqwestSessionAsync}};

pub struct ClientBuilderReqwestSessionAsync {
  pub client_builder: ClientBuilder,
  pub(crate) options: BuilderOptions,
  pub(crate) api_key: Option<String>,
  pub(crate) payload_version: String,
  pub(crate) notifier: Option<Notifier>,
  pub(crate) app: Option<App>,
  pub(crate) device: Option<Device>,
  pub(crate) sessions: Option<Vec<Session>>,
  pub(crate) session_counts: Option<Vec<SessionCount>>,
}

// #[cfg(all(feature = "reqwest", feature = "async"))]
// impl BackendBuilderTrait<ReqwestSessionDecider, Error> for ClientBuilderReqwestSessionAsync {}

impl BackendBuilderTrait<ReqwestSessionAsync, Error> for ClientBuilderReqwestSessionAsync {
  fn build(mut self) -> 
      Result<ReqwestSessionAsync, Error>
  {
      let mut missing_fields: Vec<&str> = Vec::new();

      let headers = self.options.headers.as_mut().unwrap();
      if self.api_key.is_some() {
          headers.insert(
              "Bugsnag-Api-Key".to_string(),
              self.api_key.clone().unwrap()
          );
      }

      headers.insert("Bugsnag-Payload-Version".into(), self.payload_version.clone());

      // We check the headers and not self.api_key because it is possible for
      // the user to have directly set the API key in the headers, bypassing
      // set_api_key().
      if !headers.contains_key("Bugsnag-Api-Key") {
          missing_fields.push("api_key");
      }

      if self.notifier.is_none() {
          missing_fields.push("notifier");
      }


      // Self::configure_client(&self.options, &mut self.client_builder);
      if missing_fields.len() == 0 {
          let client =
              self.client_builder
              .default_headers(self.options.headers.as_ref().unwrap().into_iter().map(
                  |(header_name, header_value)| {
                      (
                          HeaderName::from_bytes(
                              header_name.as_bytes()
                          ).unwrap(),
                          HeaderValue::from_str(&header_value).unwrap()
                      )
                  }
              ).collect::<HeaderMap>())
              .build()?;

          let payload = Payload {
              notifier: self.notifier.unwrap(),
              app: self.app,
              device: self.device,
              sessions: self.sessions,
              session_counts: self.session_counts,
          };

          let url = Cobbler::cobble(self.options)?;

          Ok(ReqwestSessionAsync {
              url,
              client,
              payload 
          })
      } else {
          Err(BuilderError::MissingField("BackendBuilderTrait<ReqwestSessionAsync, Error>", missing_fields).into())
      }
  }
}
