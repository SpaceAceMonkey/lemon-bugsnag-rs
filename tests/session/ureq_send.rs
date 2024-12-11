#[cfg(all(feature = "ureq", feature = "sync", feature = "session-client"))]
mod ureq_session_send {
    use lemon_bugsnag_rs::{
        common::{builder::client_builder::ClientBuilder, traits::{
            backend_builder_trait_sync::BackendBuilderTraitSync, client_trait_sync::ClientTraitSync
        }},
        session::payload::session_counts::session_count::SessionCount,
    };

    use crate::utility::get_session_client_builder;

    #[test]
    pub fn test_ureq_session_send() {
        let mut cb = get_session_client_builder();

        cb.set_session_counts(None);
        for _ in 0..4 {
            let session_count = SessionCount {
                started_at: chrono::Utc::now(),
                sessions_started: 1,
            };
        
            cb.add_session_count(session_count);
        }

        match cb.ureq().build().unwrap().send() {
            Ok(res) => 
            if res.status() == 202 {
                assert!(true)
            } else {
                assert!(
                    false, 
                    "unexpected response code: {}",
                    res.status()
                )
            }
            Err(error) => {
                assert!(
                    false,
                    "error_type: {:?}, error: {}",
                    error.error_type(),
                    error.error()
                )
            },
        }
    }

    #[test]
    fn test_ureq_session_configure_send() {
        use lemon_bugsnag_rs::session::payload::sessions::Session;

        let mut cb = ClientBuilder::session();

        let test_api_key = std::env::var("NAB_BUGSNAG_RS_API_KEY").unwrap();
        let test_notifier_name = "NAB BugSnag Rust";
        let test_notifier_version = "0.0.1";

        cb.configure(
            test_api_key,
            test_notifier_name,
            test_notifier_version,
            "development",
            "1.0.1"
        );

        cb.set_sessions(Some(vec![
            Session { 
                id: "1".to_string(),
                started_at: chrono::Utc::now(),
                user: None
            },
            Session { 
                id: "2".to_string(),
                started_at: chrono::Utc::now(),
                user: None
            }
        ]));

        match cb.ureq().build().unwrap().send() {
            Ok(res) => 
                if res.status() == 202 {
                    assert!(true)
                } else {
                    assert!(
                        false, 
                        "unexpected response code: {}",
                        res.status()
                    )
                }
            Err(error) => {
                assert!(
                    false,
                    "error_type: {:?}, error: {}",
                    error.error_type(),
                    error.error()
                )
            },
        }
    }
}
