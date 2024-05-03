use ureq::{AgentBuilder, Request};

use crate::{client::{builder::{builder::Cobbler, BackendBuilderTrait, BuilderOptions}, ureq_error_sync::UreqErrorSync}, error::Error, event::{error_payload::{error::Event, Payload}, notifier::Notifier}};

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
    let url = Cobbler::cobble(self.options.clone())?;
    let mut request = self.client_builder.build().post(url.as_str());
    // let mut request_clone = request.clone();

    // for headers in self.options.headers.iter().iter() {

    // }

    self.options.headers.map(|headers| {
      for (header, value) in headers.into_iter() {
        let request_clone = request.clone();
        request = request_clone.set(header.as_str(), value.as_str());
      }
    });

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
  }
}