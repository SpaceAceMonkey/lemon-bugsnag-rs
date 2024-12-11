#[cfg(all(feature = "reqwest", feature = "sync", feature = "session-client"))]
mod reqwest_session_sync {
    use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
    use lemon_bugsnag_rs::common::traits::backend_builder_trait_sync::BackendBuilderTraitSync;
    use lemon_bugsnag_rs::common::traits::decider_trait_sync::DeciderTraitSync;
    use lemon_bugsnag_rs::common::traits::client_trait_sync::ClientTraitSync;

    use crate::utility::get_session_client_builder;

    #[test]
    pub fn test_reqwest_session_send_sync() {
        let cb = get_session_client_builder();
        let mut client = cb.reqwest().blocking().build().unwrap();

        match client.send() {
            Ok(_) => {
                assert!(true);
            }
            Err(error) => {
                assert!(false, "Encountered error type {}", error);
            }
        }
    }

    #[test]
    pub fn test_reqwest_session_configure_send_sync() {
        let mut cb = ClientBuilder::session();

        cb.configure(
            std::env::var("NAB_BUGSNAG_RS_API_KEY").unwrap(),
            "Session Notifier",
            "0.0.1",
            "developement",
            "1.0.1"
        );

        let result = cb.reqwest().blocking().build()
            .unwrap().send();

        assert!(result.is_ok());
    }
}


#[cfg(all(feature = "reqwest", feature = "async", feature = "session-client"))]
mod reqwest_session_async {

    use lemon_bugsnag_rs::common::{builder::client_builder::ClientBuilder, traits::{backend_builder_trait_async::BackendBuilderTraitAsync, client_trait_async::ClientTraitAsync, decider_trait_async::DeciderTraitAsync}};

    use crate::utility::get_session_client_builder;

    #[tokio::test]
    pub async fn test_reqwest_session_send_async() {
        let cb = get_session_client_builder();
        let mut client = cb.reqwest().non_blocking()
            .build().unwrap();

        match client.send().await {
            Ok(_) => {
                assert!(true);
            }
            Err(error) => {
                assert!(false, "Encountered error type {}", error);
            }
        }
    }

    #[tokio::test]
    pub async fn test_reqwest_session_configure_send_async() {
        let mut cb = ClientBuilder::session();

        cb.configure(
            std::env::var("NAB_BUGSNAG_RS_API_KEY").unwrap(),
            "Session Notifier",
            "0.0.1",
            "development",
            "1.0.1"
        ).add().add().add().add().set_app(lemon_bugsnag_rs::session::payload::app::App { release_stage: Some("development".into()), version: Some("1.0.1".into()), ..Default::default() });

        let result = cb.reqwest().non_blocking().build()
            .unwrap().send().await;

        assert!(result.is_ok());
    }
}
