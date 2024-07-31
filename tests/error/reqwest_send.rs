#[cfg(all(feature = "reqwest", feature = "sync", feature = "error-client"))]
mod reqwest_error_sync {
    use lemon_bugsnag_rs::{
        common::traits::{
            backend_builder::BackendBuilderTrait, client_trait_sync::ClientTraitSync,
            sync_decider::SyncDeciderTrait,
        },
        error::payload::events::session::Session,
    };

    use crate::utility::{extract_event_at_index, get_error_client_builder};

    #[test]
    pub fn test_reqwest_error_sync() {
        let mut rq = get_error_client_builder();
        let mut event = extract_event_at_index(&get_error_client_builder(), 0);
        // ToDo: Figure out how session data is used in BugSnag, and how to view it.
        // NOTE: According to bugsnag: the started_at field description is as follows:
        // The time (in ISO 8601 format) at which the session started. <= Let's format
        // set_started field and check if Bugsnag populates session information then
        let session = Session::builder()
            .set_id("1234")
            .set_started_at("123456")
            .set_handled(0)
            .set_unhandled(0)
            .build()
            .unwrap();

        event.session = Some(session);
        rq.set_events(event);
        let mut rq = rq.reqwest().blocking().build().unwrap();

        let result = rq.send();

        match result {
            Ok(_) => {
                println!("Error Payload sent successfully.");
            }
            Err(error) => {
                println!("Encountered error type {}", error);
            }
        }
    }
}

#[cfg(all(feature = "reqwest", feature = "async", feature = "error-client"))]
mod reqwest_error_async {
    use lemon_bugsnag_rs::{
        common::traits::{
            backend_builder::BackendBuilderTrait, client_trait_async::ClientTraitAsync,
            sync_decider::SyncDeciderTrait,
        },
        error::payload::events::stack_trace::StackTrace,
    };

    use crate::utility::get_error_client_builder;

    #[tokio::test]
    async fn test_reqwest_error_async() {
        let mut builder = get_error_client_builder();

        match builder.events_mut() {
            Some(events) => {
                events.iter_mut().for_each(|event| {
                    event.exceptions.iter_mut().for_each(|exception| {
                        if exception.error_class == "Exception name goes here" {
                            exception.error_class = "Updated error class".into();
                        }
                    })
                });
            }
            None => (),
        }

        builder
            .events_mut()
            .as_mut()
            .unwrap()
            .get_mut(0)
            .unwrap()
            .exceptions
            .get_mut(0)
            .unwrap()
            .stack_trace
            .extend(StackTrace::grab());

        let mut rq = builder.reqwest().non_blocking().build().unwrap();
        let result = rq.send();

        match result.await {
            Ok(_) => {
                println!("Async payload sent successfully.");
            }
            Err(error) => {
                println!("Encountered error type {}", error);
            }
        }
    }

    #[tokio::test]
    pub async fn threaded_builder() {
        let mut builder = get_error_client_builder();
        let port = 80;
        let iterations = 8;
        builder.set_port(port);
        let am = std::sync::Arc::new(std::sync::Mutex::new(builder));
        let mut set = tokio::task::JoinSet::new();
        for _ in 0..iterations {
            let amc = std::sync::Arc::clone(&am);
            set.spawn(async move {
                let mut builder = amc.lock().unwrap();
                let port = builder.port().unwrap();
                builder.set_port(port + 1);
            });
        }
        while let Some(_) = set.join_next().await {}
        let builder = am.lock().unwrap();
        assert_eq!(port + iterations, builder.port().unwrap())
    }
}
