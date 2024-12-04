#[cfg(all(feature = "reqwest", feature = "sync", feature = "session-client"))]
mod reqwest_session_sync {
    use lemon_bugsnag_rs::common::traits::backend_builder_trait_sync::BackendBuilderTraitSync;
    use lemon_bugsnag_rs::common::traits::decider_trait_sync::DeciderTraitSync;
    use lemon_bugsnag_rs::common::traits::client_trait_sync::ClientTraitSync;

    use crate::utility::get_session_client_builder;

    #[test]
    pub fn test_reqwest_session_sync() {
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
}
