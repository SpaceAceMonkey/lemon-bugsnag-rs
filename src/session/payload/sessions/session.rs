use chrono::{DateTime, Utc};
use serde::Serialize;

#[cfg(feature = "optional-builders")]
use crate::common::builder::error::BuilderError;

use super::user::User;

// Remove Session as it's no longer no needed. It's shared elsewhere.
// Once removed from shared code, this can be removed safely.
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    pub id: String,
    pub started_at: DateTime<Utc>,
    pub user: Option<User>
}

#[cfg_attr(docsrs, doc(cfg(feature = "convenience-intos")))]
#[cfg(feature = "convenience-intos")]
impl Into<Vec<Session>> for Session {
  fn into(self) -> Vec<Session> {
    [self].into()
  }
}

#[cfg_attr(docsrs, doc(cfg(feature = "convenience-intos")))]
#[cfg(feature = "convenience-intos")]
impl Into<Option<Vec<Session>>> for Session {
  fn into(self) -> Option<Vec<Session>> {
    Some([self].into())
  }
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl Session {
  pub fn builder () -> SessionBuilder {
    SessionBuilder::default()
  }
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
#[derive(Clone, Debug, Default)]
pub struct SessionBuilder {
  session: Session,
  id: Option<String>,
  started_at: Option<DateTime<Utc>>
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl SessionBuilder {
  pub fn set_id<'a>(&mut self, id: impl Into<Option<&'a str>>) -> &mut Self {
    self.id = id.into().map(|item| item.into());

    self
  }

  pub fn set_started_at<'a>(&mut self, started_at: impl Into<Option<DateTime<Utc>>>) -> &mut Self {
    self.started_at = started_at.into().map(|item| item.into());

    self
  }

  pub fn set_user(&mut self, user: impl Into<Option<User>>) -> &mut Self {
    self.session.user = user.into();

    self
  }

  pub fn build(&mut self) -> Result<Session, BuilderError> {
    let mut missing_fields: Vec<String> = Vec::new();

    if self.id.is_none() {
      missing_fields.push("id".into());
    }

    if self.started_at.is_none() {
      missing_fields.push("started_at".into());
    }

    if missing_fields.len() > 0 {
      Err(BuilderError::MissingField{
        context: "session::SessionBuilder".to_string(),
        fields: missing_fields,
      })
    } else {
      self.session.id = self.id.clone().unwrap();
      self.session.started_at = self.started_at.clone().unwrap();

      Ok(self.session.clone())
    }
  }
}