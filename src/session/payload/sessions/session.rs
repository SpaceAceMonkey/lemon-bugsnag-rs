use serde::Serialize;

use crate::common::builder::error::BuilderError;

use super::user::User;

// Remove Session as it's no longer no needed. It's shared elsewhere.
// Once removed from shared code, this can be removed safely.
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub started_at: String,
    pub user: Option<User>
}

impl Session {
  pub fn builder () -> SessionBuilder {
    SessionBuilder::default()
  }
}

#[derive(Clone, Debug, Default)]
pub struct SessionBuilder {
  session: Session,
  id: Option<String>,
  started_at: Option<String>
}

impl SessionBuilder {
  pub fn set_id<'a>(&mut self, id: impl Into<Option<&'a str>>) -> &mut Self {
    self.id = id.into().map(|item| item.into());

    self
  }

  pub fn set_started_at<'a>(&mut self, started_at: impl Into<Option<&'a str>>) -> &mut Self {
    self.started_at = started_at.into().map(|item| item.into());

    self
  }

  pub fn set_user(&mut self, user: impl Into<Option<User>>) -> &mut Self {
    self.session.user = user.into();

    self
  }

  pub fn build(&mut self) -> Result<Session, BuilderError> {
    let mut missing_fields = Vec::new();

    if self.id.is_none() {
      missing_fields.push("id");
    }

    if self.started_at.is_none() {
      missing_fields.push("started_at");
    }

    if missing_fields.len() > 0 {
      Err(BuilderError::MissingField("session::SessionBuilder", missing_fields))
    } else {
      self.session.id = self.id.clone().unwrap();
      self.session.started_at = self.started_at.clone().unwrap();

      Ok(self.session.clone())
    }
  }
}