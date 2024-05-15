use ureq::AgentBuilder;

use crate::{client::{builder::{BuilderOptions}, ureq_error_sync::UreqErrorSync}, error::{BuilderError, Error}, event::{error_payload::{error::Event, Payload}, notifier::Notifier}};
use crate::client::builder::cobbler::Cobbler;
use crate::client::builder::traits::backend_builder::BackendBuilderTrait;

#[cfg(feature = "ureq")]
pub struct ClientBuilderUreqErrorSync {
  pub client_builder: AgentBuilder,
  pub(crate) options: BuilderOptions,
  pub(crate) api_key: Option<String>,
  pub(crate) payload_version: String,
  pub(crate) notifier: Option<Notifier>,
  pub(crate) events: Option<Vec<Event>>,
}

#[cfg(feature = "ureq")]
impl BackendBuilderTrait<UreqErrorSync, Error> for ClientBuilderUreqErrorSync {
  fn build(self) -> Result<UreqErrorSync, Error> {
    let mut missing_fields: Vec<&str> = Vec::new();

    if self.notifier.is_none() {
      missing_fields.push("notifier");
    }

    if self.events.is_none() {
      missing_fields.push("events");
    }

    if missing_fields.len() == 0 {
      let url = Cobbler::cobble(self.options.clone())?;
      let mut request = self.client_builder.build().post(url.as_str());

      match self.options.headers {
          Some(headers) => {
            for (header, value) in headers.into_iter() {
              request = request.set(header.as_str(), value.as_str());
            }
          },
          None => (),
      };

      let payload = Payload {
        api_key: self.api_key,
        payload_version: self.payload_version,
        notifier: self.notifier.unwrap(),
        events: self.events.unwrap(),
      };

      Ok(UreqErrorSync {
          url,
          request,
          payload,
      })
    } else {
      Err(BuilderError::MissingField("BackendBuilderTrait<UreqErrorSync, Error>", missing_fields).into())
    }
  }
}