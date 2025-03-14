use chrono::{DateTime, Utc};
use serde::Serialize;

#[cfg(feature = "optional-builders")]
use crate::common::builder::error::BuilderError;

use super::user::User;

/// A struct which contains information about a single user session.
///
/// ```
/// use lemon_bugsnag_rs::session::payload::sessions::Session;
///
/// // You can get an empty Session object to configure at your leisure.
/// let mut session = Session::default();
///
/// // Alternatively
/// let session = Session {
///   id: "Session ID".to_string()
///   , started_at: chrono::Utc::now()
///   , user: Some(lemon_bugsnag_rs::session::payload::sessions::User {
///     id: Some("a_user_id".to_string())
///     , name: Some("A User".to_string())
///     , email: Some("auser@somedomain.host".to_string())
///   })
/// };
/// ```
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Session {
    /// A string to identify this session.
    pub id: String,
    /// [DateTime] to mark the start of the session.
    pub started_at: DateTime<Utc>,
    /// A [User] struct with additional information about the user attached to
    /// this session.
    pub user: Option<User>,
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
    /// Returns a [SessionBuilder] for use in configuring and building
    /// [Session] structs.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::sessions::Session;
    ///
    /// let mut builder = Session::builder();
    /// ```
    pub fn builder() -> SessionBuilder {
        SessionBuilder::default()
    }
}

/// Builder struct used to generate [Session] structs.
///
/// ```
/// use lemon_bugsnag_rs::session::payload::sessions::Session;
///
/// let mut sb = Session::builder();
/// sb.set_id("session_id")
///   .set_started_at(chrono::Utc::now())
///   .set_user(None);
///
/// let session = sb.build();
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
#[derive(Clone, Debug, Default)]
pub struct SessionBuilder {
    session: Session,
    id: Option<String>,
    started_at: Option<DateTime<Utc>>,
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl SessionBuilder {
    /// Set the ID of this session.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::sessions::Session;
    ///
    /// let mut sb = Session::builder();
    /// sb.set_id("session_id");
    /// ```
    pub fn set_id<'a>(&mut self, id: impl Into<Option<&'a str>>) -> &mut Self {
        self.id = id.into().map(|item| item.into());

        self
    }

    /// Set the time that this session started.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::sessions::Session;
    ///
    /// let mut sb = Session::builder();
    /// sb.set_started_at(chrono::Utc::now());
    /// ```
    pub fn set_started_at<'a>(
        &mut self,
        started_at: impl Into<Option<DateTime<Utc>>>,
    ) -> &mut Self {
        self.started_at = started_at.into().map(|item| item.into());

        self
    }

    /// Attach a [User] struct to the [Session].
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::sessions::Session;
    /// use lemon_bugsnag_rs::session::payload::sessions::User;
    ///
    /// let mut sb = Session::builder();
    /// sb.set_user(User {
    ///     id: Some("a_user_id".to_string())
    ///     , name: Some("A User".to_string())
    ///     , email: Some("auser@somedomain.host".to_string())
    ///   });
    /// ```
    pub fn set_user(&mut self, user: impl Into<Option<User>>) -> &mut Self {
        self.session.user = user.into();

        self
    }

    /// Build and return a [Session] struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::sessions::Session;
    /// use lemon_bugsnag_rs::session::payload::sessions::User;
    ///
    /// let mut sb = Session::builder();
    ///
    /// sb.set_id("session_id")
    ///   .set_started_at(chrono::Utc::now())
    ///   .set_user(User {
    ///     id: Some("a_user_id".to_string())
    ///     , name: Some("A User".to_string())
    ///     , email: Some("auser@somedomain.host".to_string())
    ///   });
    ///
    /// match sb.build() {
    ///   Ok(session) => {
    ///     // Do things with your new `session` struct.
    ///   },
    ///   Err(error) => {
    ///     // The error binding contains a BuilderError, which
    ///     // you can process to track and/or fix the probem.
    ///   }
    /// }
    /// ```
    pub fn build(&mut self) -> Result<Session, BuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.id.is_none() {
            missing_fields.push("id".into());
        }

        if self.started_at.is_none() {
            missing_fields.push("started_at".into());
        }

        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField {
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
