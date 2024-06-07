use std::ops::{Deref, DerefMut};

use crate::common::builder::client_builder_internal::ClientBuilderInternal;
use super::payload::notifier::Notifier;

/// Builder specific to the sessions API.
pub struct SessionClientBuilderInternal {
  pub(crate) builder_internal: ClientBuilderInternal,
  pub(crate) notifier: Option<Notifier>,
}

impl Deref for SessionClientBuilderInternal {
  type Target = ClientBuilderInternal;

  fn deref(&self) -> &Self::Target {
      &self.builder_internal
  }
}

impl DerefMut for SessionClientBuilderInternal {
  fn deref_mut(&mut self) -> &mut Self::Target {
      &mut self.builder_internal
  }
}

impl SessionClientBuilderInternal {
  pub fn reqwest (self) {

  }
}
