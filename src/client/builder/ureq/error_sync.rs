use serde::de::value;
use ureq::AgentBuilder;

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
    self.options.headers.map(|headers| {
        headers.iter().for_each(|(key, value)| {
          // Iterate over headers without using closures here. I.E. For iterators
          // for in, etc.
          // request = request.set(key, value);
        })
      }
    );
    // .set(header, value);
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