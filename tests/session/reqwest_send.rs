#[cfg(all(feature = "reqwest", feature = "sync", feature = "session-client"))]
mod reqwest_session_sync {
    use lemon_bugsnag_rs::common::builder::client_builder_internal::ClientBuilder;
    use lemon_bugsnag_rs::common::traits::client_trait_sync::ClientTraitSync;
    use lemon_bugsnag_rs::common::traits::{backend_builder::BackendBuilderTrait, sync_decider::SyncDeciderTrait};

    use crate::utility::get_session_client_builder;

    #[test]
    pub fn test_request_session_sync() {
        let cb = get_session_client_builder();
        let mut client = cb.reqwest().blocking().build().unwrap();

        match client.send() {
            Ok(_) => {
                println!("Session Payload sent successfully.");
            }
            Err(error) => {
                println!("Encountered error type {}", error);
            }
        }
    }

    #[test]
    pub fn test_configure() {
        let mut cb = ClientBuilder::session();

        cb.configure(
            "API_KEY",
            "Session Notifier",
            "0.0.1"
        );

        let result = cb.reqwest().blocking().build().unwrap().send();

        assert!(result.is_ok());
    }
}


#[cfg(all(feature = "reqwest", feature = "async", feature = "session-client"))]
mod reqwest_session_async {
    use lemon_bugsnag_rs::common::traits::{backend_builder::BackendBuilderTrait, client_trait_async::ClientTraitAsync, sync_decider::SyncDeciderTrait};

    use crate::utility::get_session_client_builder;

    #[tokio::test]
    pub async fn test_request_session_async() {
        let cb = get_session_client_builder();
        let mut client = cb.reqwest().non_blocking().build().unwrap();

        match client.send().await {
            Ok(_) => {
                println!("Session Payload sent successfully.");
            }
            Err(error) => {
                println!("Encountered error type {}", error);
            }
        }
    }
}
