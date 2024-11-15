#[cfg(all(feature = "ureq", feature = "sync", feature = "session-client"))]
mod ureq_session_sync {
    use lemon_bugsnag_rs::{
        common::traits::{
            backend_builder_trait_sync::BackendBuilderTraitSync, client_trait_sync::ClientTraitSync
        },
        session::payload::session_counts::session_count::SessionCount,
    };

    use crate::utility::get_session_client_builder;

    #[test]
    pub fn ureq_sync_session() {
        let mut cb = get_session_client_builder();

        cb.set_session_counts(None);
        for i in 0..4 {
            let session_count = SessionCount::builder()
                .set_started_at(chrono::Utc::now())
                .set_sessions_started(i)
                .build()
                .unwrap();

            cb.add_session_count(session_count);
        }

        assert!(
            cb.ureq().build().unwrap().send().is_ok(),
            "Error sending Ureq sessions payload."
        );
    }
}
