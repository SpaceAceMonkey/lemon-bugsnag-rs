#[cfg(all(feature = "reqwest", feature = "sync", feature = "error-client"))]
mod reqwest_error_sync {
    use lemon_bugsnag_rs::{
        common::traits::{
            backend_builder_trait_sync::BackendBuilderTraitSync, decider_trait_sync::DeciderTraitSync, client_trait_sync::ClientTraitSync
        },
        error::payload::events::session::Session,
    };

    use crate::utility::{extract_event_at_index, get_error_client_builder};

    use chrono::Timelike;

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
            .set_started_at(chrono::Utc::now().with_minute(10).unwrap())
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
    use lemon_bugsnag_rs::common::traits::{
        backend_builder_trait_async::BackendBuilderTraitAsync, decider_trait_async::DeciderTraitAsync, client_trait_async::ClientTraitAsync
    };

    use crate::utility::get_error_client_builder;

    #[tokio::test]
    async fn test_reqwest_error_async() {
        let mut builder = get_error_client_builder();

        let mut events = builder.events().unwrap();
        for event in events.iter_mut() {
            for exception in event.exceptions.iter_mut() {
                exception.error_class = "Updated error class for test_reqwest_error_async()".into();
            }
        }

        builder.set_events(events);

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
