use crate::error::error_client_builder::ErrorClientBuilder;
use ureq::AgentBuilder;
use super::blocking::ClientBuilderUreqErrorSync;

impl ErrorClientBuilder {
  pub fn ureq(&self) -> ClientBuilderUreqErrorSync {
      ClientBuilderUreqErrorSync {
          client_builder: AgentBuilder::new(),
          options: self.options.clone(),
          api_key: self.api_key.clone(),
          payload_version: self.payload_version_override.clone().unwrap_or(
              self.payload_version.clone()
          ),
          notifier: self.notifier.clone(),
          events: self.events.clone()
      }
  }
}