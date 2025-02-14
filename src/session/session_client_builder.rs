use std::{collections::HashMap, ops::{Deref, DerefMut}};
use chrono::Utc;
use chrono::{DateTime, Timelike};
use super::payload::{
    app::App, device::Device, notifier::Notifier, session_counts::session_count::SessionCount,
    sessions::Session,
};
use crate::common::builder::client_builder::ClientBuilderInternal;

#[cfg(feature = "reqwest")]
use super::reqwest::builder::decider::ReqwestSessionDecider;
#[cfg(feature = "ureq")]
use ureq::AgentBuilder;
#[cfg(all(feature = "ureq", feature = "sync"))]
use super::ureq::builder::blocking::ClientBuilderUreqSessionSync;

/// Builder specific to the sessions API.
/// /// ```
/// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
/// 
/// // Obtain a SessionClientBuilder
/// let mut cb = ClientBuilder::session();
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct SessionClientBuilder {
    pub(crate) builder_internal: ClientBuilderInternal,
    pub(crate) notifier: Option<Notifier>,
    pub(crate) app: Option<App>,
    pub(crate) device: Option<Device>,
    pub(crate) sessions: Option<Vec<Session>>,
    pub(crate) session_counts: Option<HashMap<String, SessionCount>>
}

impl SessionClientBuilder {
    /// Adds a session to session_counts using the current time down to the
    /// minute for the started_at field. If a SessionCount struct with the same
    /// started_at time already exists in session_counts, its sessions_started
    /// value will be incremented. See [`Self::add_session_count()`] for a way
    /// to add a session while specifying the timestamp and increment size.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// 
    /// // Obtain a SessionClientBuilder
    /// let mut cb = ClientBuilder::session();
    /// 
    /// // Call add() to add a session to the builder.
    /// cb.add();
    /// 
    /// // Assert that one session was added
    /// assert!(cb.session_counts().is_some());
    /// assert_eq!(cb.session_counts().unwrap().keys().len(), 1);
    /// ```
    pub fn add(&mut self) -> &mut Self {
        let mut time = chrono::Utc::now();
        time = time.with_second(0)
            .unwrap_or(time);
        time = time
            .with_nanosecond(0).unwrap_or(time);

        self.add_with_time_and_count(time, 1);

        self
    }

    /// Add a SessionCount to self.session_counts. If self.session_counts
    /// already contains a SessionCount object for the same started_at
    /// timestamp, the exising SessionCount and the new SessionCount will
    /// have their sessions_started keys added together and will be combined
    /// into a single SessionCount struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::session::payload::session_counts::session_count::{
    ///     SessionCount
    /// };
    /// 
    /// // Obtain a SessionClientBuilder
    /// let mut cb = ClientBuilder::session();
    /// let session_count = SessionCount::default();
    /// 
    /// cb.add_session_count(session_count);
    /// 
    /// // Assert that one session count was added
    /// assert!(cb.session_counts().is_some());
    /// assert_eq!(cb.session_counts().unwrap().keys().len(), 1);
    /// ```
    pub fn add_session_count(&mut self, session_count: SessionCount) -> &mut Self {
        self.add_with_time_and_count(
            session_count.started_at
            , session_count.sessions_started
        );

        self
    }

    /// Used by add_session_count() and add() to normalize the data format
    /// and add a session to session_counts.
    fn add_with_time_and_count(
        &mut self, time: DateTime<Utc>
        , count: u16
    ) -> &mut Self {
        let timestamp = time.to_rfc3339_opts(
            chrono::SecondsFormat::Millis,
            true
        );

        if self.session_counts.is_none() {
            self.session_counts = Some(HashMap::new());
        }

        let session_counts =
            self.session_counts.as_mut().unwrap();

        if let Some(existing_session) =
            session_counts.get_mut(&timestamp) {
                existing_session.sessions_started += count;
            } else {
                session_counts.insert(timestamp, SessionCount {
                    started_at: time,
                    sessions_started: count,
                }
            );
        }

        self
    }

    /// Get the app field from the SessionClientBuilder struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// cb.configure(
    ///   "Fake API Key",
    ///   "NAB BugSnag library notifier",
    ///   "Version 2.0",
    ///   Some("development"),
    ///   Some("1.0.0")
    /// );
    ///
    /// assert!(cb.app().is_some());
    /// cb.app().unwrap();
    /// ```
    pub fn app(&self) -> Option<&App> {
        self.app.as_ref()
    }

    /// Creates a valid session payload with backtrace from a minimal
    /// configuration
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// cb.configure(
    ///   "Fake API Key",
    ///   "NAB BugSnag library notifier",
    ///   "Version 2.0",
    ///   Some("development"),
    ///   Some("1.0.0")
    /// );
    /// ```
    pub fn configure<'a>(
        &mut self,
        api_key: impl Into<String>,
        notifier_name: impl Into<String>,
        notifier_version: impl Into<String>,
        app_release_stage: impl Into<Option<&'a str>>,
        app_version: impl Into<Option<&'a str>>
    ) -> &mut Self {
        let (notifier_name, notifier_version): (String, String) = (notifier_name.into(), notifier_version.into());

        self.api_key = Some(api_key.into());

        self.notifier = Some(Notifier {
            name: notifier_name.clone(),
            version: notifier_version.clone(),
            url: None,
        });

        self.app = Some(App {
            release_stage: app_release_stage.into().map(|val| val.into()),
            version: app_version.into().map(|val| val.into()),
            ..App::default()
        });

        self
    }

    /// Get the device field from the SessionClientBuilder struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// cb.configure(
    ///   "Fake API Key",
    ///   "NAB BugSnag library notifier",
    ///   "Version 2.0",
    ///   Some("development"),
    ///   Some("1.0.0")
    /// );
    /// 
    /// // Create a device and add it to the builder.
    /// let device = Device::default();
    /// cb.set_device(device);
    ///
    /// # assert!(cb.device().is_some());
    /// cb.device().unwrap();
    /// ```
    pub fn device(&self) -> Option<&Device> {
        self.device.as_ref()
    }

    /// Get the notifier field from the SessionClientBuilder struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// cb.configure(
    ///   "Fake API Key",
    ///   "NAB BugSnag library notifier",
    ///   "Version 2.0",
    ///   Some("development"),
    ///   Some("1.0.0")
    /// );
    ///
    /// assert!(cb.notifier().is_some());
    /// cb.notifier().unwrap();
    /// ```
    pub fn notifier(&self) -> Option<&Notifier> {
        self.notifier.as_ref()
    }

    /// Set the notifier field from the SessionClientBuilder struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::session::payload::notifier::Notifier;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// let notifier = Notifier::default();
    /// 
    /// // Give the notifier a value.
    /// cb.set_notifier(notifier);
    /// 
    /// // Unset the notifier.
    /// cb.set_notifier(None);
    /// ```
    pub fn set_notifier(&mut self, notifier: impl Into<Option<Notifier>>) -> &mut Self {
        self.notifier = notifier.into();

        self
    }

    /// Set the app field from the SessionClientBuilder struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::session::payload::app::App;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// let app = App::default();
    /// 
    /// // Give the app a value.
    /// cb.set_app(app);
    /// 
    /// // Unset the app.
    /// cb.set_app(None);
    /// ```
    pub fn set_app(&mut self, app: impl Into<Option<App>>) -> &mut Self {
        self.app = app.into();

        self
    }

    /// Set the device field from the SessionClientBuilder struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// let device = Device::default();
    ///
    /// // Give the device a value.
    /// cb.set_device(device);
    /// 
    /// // Unset the device.
    /// cb.set_device(None);
    /// ```
    pub fn set_device(&mut self, device: impl Into<Option<Device>>) -> &mut Self {
        self.device = device.into();

        self
    }

    /// Get the sessions field from the SessionClientBuilder struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::session::payload::sessions::Session;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// cb.configure(
    ///   "Fake API Key",
    ///   "NAB BugSnag library notifier",
    ///   "Version 2.0",
    ///   Some("development"),
    ///   Some("1.0.0")
    /// );
    /// 
    /// let session = Session::default();
    /// cb.set_sessions(session);
    /// // If convenience-intos feature is disabled, you must manually create
    /// // a vector of sessions.
    /// // cb.set_sessions(vec![session]);
    ///
    /// # assert!(cb.sessions().is_some());
    /// cb.sessions().unwrap();
    /// 
    /// ```
    pub fn sessions(&self) -> Option<&Vec<Session>> {
        self.sessions.as_ref()
    }

    /// Set the sessions field from the SessionClientBuilder struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::session::payload::sessions::Session;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// let session = Session::default();
    ///
    /// // Give the session a value.
    /// cb.set_sessions(session);
    /// 
    /// // Unset the session.
    /// cb.set_sessions(None);
    /// ```
    pub fn set_sessions(&mut self, sessions: impl Into<Option<Vec<Session>>>) -> &mut Self {
        self.sessions = sessions.into();

        self
    }

    /// Get the session_counts field from the SessionClientBuilder struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::session::payload::session_counts::SessionCount;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// cb.configure(
    ///   "Fake API Key",
    ///   "NAB BugSnag library notifier",
    ///   "Version 2.0",
    ///   Some("development"),
    ///   Some("1.0.0")
    /// );
    ///
    /// // Call add() to add a session to the builder.
    /// cb.add();
    ///
    /// # assert!(cb.session_counts().is_some());
    /// cb.session_counts().unwrap();
    /// ```
    pub fn session_counts(&self) -> Option<&HashMap<String, SessionCount>> {
        self.session_counts.as_ref()
    }

    /// Set the session_counts field from the SessionClientBuilder struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::session::payload::session_counts::SessionCount;
    /// use std::collections::HashMap;
    /// use chrono::{ Utc, Timelike };
    /// 
    /// let mut cb = ClientBuilder::session();
    /// let mut session_count = SessionCount::default();
    /// // Get the current time.
    /// let mut timestamp = Utc::now();
    /// // Create a SessionCount using the current time, truncated to minutes.
    /// timestamp = timestamp.with_second(0).unwrap_or(timestamp);
    /// timestamp = timestamp.with_nanosecond(0).unwrap_or(timestamp);
    /// let time = timestamp.to_rfc3339_opts(
    ///     chrono::SecondsFormat::Millis,
    ///     true
    /// );
    /// session_count.started_at = timestamp;
    /// session_count.sessions_started = 4;
    /// 
    /// // Create a HashMap with a String keys to hold timestamps, and
    /// // SessionCount values.
    /// let mut map: HashMap<String, SessionCount> = HashMap::new();
    /// // Insert our newly-created SessionCount.
    /// map.insert(time, session_count);
    /// 
    /// // Give the session_counts a value.
    /// cb.set_session_counts(map);
    /// 
    /// // Unset the session_counts.
    /// cb.set_session_counts(None);
    /// ```
    pub fn set_session_counts(
        &mut self,
        session_counts: impl Into<Option<HashMap<String, SessionCount>>>,
    ) -> &mut Self {
        self.session_counts = session_counts.into();
        
        self
    }

    /// Adds the SessionCounts in session_counts to self.session_counts.
    /// In the case of duplicate timstamps, either within the session_counts
    /// passed into the function or already present in self.session_counts,
    /// the SessionCount structs will be combined and have their
    /// sessions_started added together.
    /// 
    /// This value will still be truncated to the minute, as expected by the
    /// BugSnag Sessions API.
    ///
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// use lemon_bugsnag_rs::session::payload::session_counts::SessionCount;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// let session_count = SessionCount::default();
    /// let session_vec = vec![session_count];
    /// 
    /// cb.set_session_counts_from_vec(session_vec);
    /// 
    /// // Verify session counts was added from the vec
    /// assert!(cb.session_counts().is_some());
    /// assert_eq!(cb.session_counts().unwrap().keys().len(), 1);
    /// ```
    pub fn set_session_counts_from_vec(
        &mut self,
        session_counts: impl Into<Option<Vec<SessionCount>>>,
    ) -> &mut Self {
        let maybe_vector: Option<Vec<SessionCount>> = session_counts.into();
        if let Some(session_counts_vector) = maybe_vector {
            for session_count in session_counts_vector {
                self.add_session_count(session_count);
            }
        } else {
            self.session_counts = None;
        }

        self
    }
}

// Implement functions to return backend-specific client builders.
impl SessionClientBuilder {
    #[cfg_attr(docsrs, doc(cfg(feature = "ureq")))]
    #[cfg(feature = "ureq")]
    /// Adds a `ureq` function to [SessionClientBuilder] which will return
    /// an instance of [ClientBuilderUreqSessionSync].
    /// 
    /// # Important methods
    /// 
    /// * `ureq()` - Returns a [ClientBuilderUreqSessionSync] which can be used to
    ///     configure a [crate::session::ureq::client::blocking::UreqSessionSync].
    ///
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// cb.configure(
    ///   "Fake API Key",
    ///   "NAB BugSnag library notifier",
    ///   "Version 2.0",
    ///   Some("development"),
    ///   Some("1.0.0")
    /// );
    ///
    /// cb.ureq();
    /// ```
    pub fn ureq(self) -> ClientBuilderUreqSessionSync {
        ClientBuilderUreqSessionSync {
            client_builder: AgentBuilder::new(),
            options: self.options.clone(),
            api_key: self.api_key.clone(),
            payload_version: self.payload_version_override.clone().unwrap_or(
                self.payload_version.clone()
            ),
            notifier: self.notifier.clone(),
            app: self.app.clone(),
            device: self.device.clone(),
            sessions: self.sessions.clone(),
            session_counts: self.session_counts.and_then(|session_counts| {
                Some(session_counts.values().cloned().collect())
            }),
        }
    }

    /// Adds a `reqwest` function to [SessionClientBuilder] which will return
    /// an instance of [ReqwestSessionDecider].
    /// 
    /// # Important methods
    /// 
    /// * `reqwest()` - Returns a [ReqwestSessionDecider] which can be used to
    ///     build a decider, which can be used to configure a either a
    ///     [crate::session::reqwest::client::blocking::ReqwestSessionSync] or a
    ///     [crate::session::reqwest::client::non_blocking::ReqwestSessionAsync].
    ///
    /// ```
    /// use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    /// 
    /// let mut cb = ClientBuilder::session();
    /// cb.configure(
    ///   "Fake API Key",
    ///   "NAB BugSnag library notifier",
    ///   "Version 2.0",
    ///   Some("development"),
    ///   Some("1.0.0")
    /// );
    ///
    /// cb.reqwest();
    /// ```
    #[cfg_attr(docsrs, doc(cfg(feature = "reqwest")))]
    #[cfg(feature = "reqwest")]
    pub fn reqwest(&self) -> ReqwestSessionDecider {
        ReqwestSessionDecider {
            builder: self.clone(),
        }
    }
}

impl Deref for SessionClientBuilder {
    type Target = ClientBuilderInternal;

    fn deref(&self) -> &Self::Target {
        &self.builder_internal
    }
}

impl DerefMut for SessionClientBuilder {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.builder_internal
    }
}


#[cfg(test)]
mod test_session_client_builder {
    use crate::common::builder::client_builder::ClientBuilder;
    use chrono::{Duration, Timelike };
    use crate::session::payload::session_counts::session_count::SessionCount;

    #[test]
    fn test_add() {
        let mut cb = ClientBuilder::session();
        assert!(cb.session_counts.as_ref().is_none());
        cb.add();
        assert_eq!(cb.session_counts.as_ref().unwrap().len(), 1);
        
        for timestamp in cb.session_counts.as_ref().unwrap().keys() {
            let session_count = cb.session_counts
                .as_ref().unwrap().get(timestamp).unwrap();
            assert_eq!(session_count.sessions_started, 1);
        }
    }

    #[test]
    fn test_add_session_count() {
        let mut time = chrono::Utc::now();
        time = time.with_second(0)
            .unwrap_or(time);
        time = time
            .with_nanosecond(0).unwrap_or(time);
        
        let mut cb = ClientBuilder::session();
        assert!(cb.session_counts.is_none());
        let mut count = SessionCount {
            started_at: time,
            sessions_started: 1,
        };

        cb.add_session_count(
            count.clone()
        );

        count.sessions_started = 3;
        cb.add_session_count(
            count.clone()
        );

        assert_eq!(cb.session_counts.as_ref().unwrap().len(), 1);
        let key = count.started_at.to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let counts = cb.session_counts.as_ref().unwrap();
        let inserted = counts.get(&key).unwrap();
        assert_eq!(inserted.started_at, time);
        assert_eq!(inserted.sessions_started, 4);

        time = time + Duration::new(60, 0).unwrap();
        count = SessionCount {
            started_at: time,
            sessions_started: 2
        };

        cb.add_session_count(
            count.clone()
        );
        assert_eq!(cb.session_counts.as_ref().unwrap().len(), 2);
        let key = count.started_at.to_rfc3339_opts(chrono::SecondsFormat::Millis, true);
        let counts = cb.session_counts.as_ref().unwrap();
        let inserted = counts.get(&key).unwrap();
        assert_eq!(inserted.started_at, time);
        assert_eq!(inserted.sessions_started, 2);
    }    
}
