#[cfg(all(feature = "ureq", feature = "sync", feature = "error-client"))]
mod ureq_error_sync {
    use lemon_bugsnag_rs::common::traits::{backend_builder::BackendBuilderTrait, client_trait_sync::ClientTraitSync};

    use crate::utility::get_error_client_builder;

    // #[test]
    // pub fn test_ureq_error_sync() {
    //     let mut cb = get_error_client_builder();

        
    //     match cb.events_mut() {
    //         Some(events) => {
    //             events.iter_mut().for_each(|event| {
    //                 event.exceptions.iter_mut().for_each(|exception| {
    //                     exception.error_class = "Sync/async: sync.".into();
    //                 })
    //             });
    //         },
    //         None => ()
    //     }
        
    //     match cb.ureq().build().unwrap().send() {
    //         Ok(_) => (),
    //         Err(_) => assert!(false, "Error sending Ureq sync request."),
    //     }
    // }
}
