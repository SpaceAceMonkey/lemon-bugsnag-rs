#[cfg(all(feature = "ureq", feature = "sync", feature = "error-client"))]
mod ureq_error_sync {
    use lemon_bugsnag_rs::common::traits::{backend_builder::BackendBuilderTrait, client_trait_sync::ClientTraitSync};

    use crate::utility::get_error_client_builder;

    #[test]
    fn test_ureq_error_sync() {
        let mut cb = get_error_client_builder();

        let mut events = cb.events().unwrap();
        for event in events.iter_mut() {
            for exception in event.exceptions.iter_mut() {
                exception.error_class = "Updated error class for test_ureq_error_async()".into();
            }
        };

        cb.set_events(events);

        let mut rq = cb.ureq().build().unwrap();
        let result = rq.send();
        
        match result {
            Ok(_) => (),
            Err(_) => assert!(false, "Error sending Ureq sync request."),
        }
    }
}
