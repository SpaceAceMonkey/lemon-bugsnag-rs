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
/// TODO: Adding optional fields like app & device here. Should we be?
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
    pub fn add_session_count(&mut self, session_count: SessionCount) -> &mut Self {
        self.add_with_time_and_count(
            session_count.started_at
            , session_count.sessions_started
        );

        self
    }

    fn add_with_time_and_count(&mut self, time: DateTime<Utc>, count: u16) -> &mut Self {
        let timestamp = time.to_rfc3339_opts(
            chrono::SecondsFormat::Millis,
            true
        );

        if self.session_counts.is_none() {
            self.session_counts = Some(HashMap::new());
        }

        let session_counts = self.session_counts.as_mut().unwrap();

        if let Some(existing_session) = session_counts.get_mut(&timestamp) {
            existing_session.sessions_started += count;
        } else {
            session_counts.insert(timestamp, SessionCount {
                started_at: time,
                sessions_started: count,
            });
        }

        self
    }

    pub fn notifier(&self) -> Option<&Notifier> {
        self.notifier.as_ref()
    }

    pub fn set_notifier(&mut self, notifier: impl Into<Option<Notifier>>) -> &mut Self {
        self.notifier = notifier.into();

        self
    }

    pub fn app(&self) -> Option<&App> {
        self.app.as_ref()
    }

    pub fn set_app(&mut self, app: impl Into<Option<App>>) -> &mut Self {
        self.app = app.into();

        self
    }

    pub fn device(&self) -> Option<&Device> {
        self.device.as_ref()
    }

    pub fn set_device(&mut self, device: impl Into<Option<Device>>) -> &mut Self {
        self.device = device.into();

        self
    }

    pub fn sessions(&self) -> Option<&Vec<Session>> {
        self.sessions.as_ref()
    }

    pub fn set_sessions(&mut self, sessions: impl Into<Option<Vec<Session>>>) -> &mut Self {
        self.sessions = sessions.into();

        self
    }

    pub fn session_counts(&self) -> Option<&HashMap<String, SessionCount>> {
        self.session_counts.as_ref()
    }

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

    /// Creates a valid session payload with backtrace from a minimal
    /// configuration
    /// TODO: Barebones implementation of a configure function. Can adding
    /// a single session here be a better idea?
    /// self.session = Session {...}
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
}

// Implement functions to return backend-specific client builders.
impl SessionClientBuilder {
    #[cfg_attr(docsrs, doc(cfg(feature = "ureq")))]
    #[cfg(feature = "ureq")]
    /// Adds a `ureq` function` to [SessionClientBuilder] which will reutn
    /// an instance of [ClientBuilderUreqSessionSync].
    /// 
    /// # Important methods
    /// 
    /// * `ureq()` - Returns a [ClientBuilderUreqSessionSync] which can be used to
    ///     configure a [crate::session::ureq::client::blocking::UreqSessionSync].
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
