mod utility;
use lemon_bugsnag_rs::event::{error_payload::{error::Event, exception::Exception}, stack_trace::StackTrace};
use utility::{get_error_client_builder, get_event_builder};

mod error_event {
    use std::collections::HashMap;

    use lemon_bugsnag_rs::event::{error_payload::{error::{Event, EventBuilder}, exception::Exception, feature_flag::{self, FeatureFlag}, session::{EventSession, EventSessionEvent}}, session::Session, stack_trace::{StackTrace, StackTraceBuilder}};
    use serde::Serialize;

    use crate::utility::{get_error_client_builder, get_event_builder};

    #[test]
    pub fn metadata() {
        let mut builder = get_error_client_builder();

        let mut event_builder = get_event_builder();

        let mut metadata = HashMap::new();
        metadata.insert("key_one".into(), "value 1".into());
        metadata.insert("key_two".into(), "value 2".into());

        event_builder.set_meta_data(metadata.clone());
        builder.set_events(event_builder.build().unwrap());

        let events = builder.events().unwrap();
        let event = events.get(0).unwrap();
        
        assert_eq!(event.meta_data.clone().unwrap(), metadata);
    }

    #[test]
    pub fn feature_flag() {
        let mut builder = get_error_client_builder();
        let mut event_builder = get_event_builder();

        let feature_flag_base = FeatureFlag { 
            feature_flag: "Feature Flag Test".into(),
            variant: Some("Feature Flag Variant Test".into())
        };

        event_builder.set_feature_flags(feature_flag_base.clone());
        builder.set_events(event_builder.build().unwrap());

        let events = builder.events().unwrap();
        let event = events.get(0).unwrap();
        let feature_flags = event.feature_flags.clone().unwrap();
        let feature_flag = feature_flags.get(0).unwrap();

        assert_eq!(feature_flag, &feature_flag_base);
    }

    #[test]
    pub fn event_session() {
        let mut builder = get_error_client_builder();
        let mut event_builder = get_event_builder();


        let id = "2".to_string();
        let started_at = "Some date".to_string();
        let handled = 32;
        let unhandled = 64;

        let session = EventSession {
            common: Session {
                id,
                started_at,
            },
            events: EventSessionEvent {
                handled,
                unhandled,
            },
        };

        event_builder.set_session(session.clone());
        builder.set_events(event_builder.build().unwrap());
        let events = builder.events().unwrap();
        let event = events.get(0).unwrap();

        assert_eq!(*event.session.as_ref().unwrap(), session);
    }
}

#[test]
pub fn test_mutable_getters() {
    let mut builder = get_error_client_builder();
    let from_some = "test_mutable_getters() from some";
    let from_none = None;

    assert_ne!(builder.api_key(), None);
    // match builder.api_key_mut() {
    //     Some(api_key) => api_key = Some(from_some.to_string()),
    //     None => (),
    // }
    // *endpoint = from_some.clone(),
    //     None => {builder.set_endpoint(from_none.clone());},
    // }
    assert_eq!(builder.endpoint(), from_none.clone());

    *builder.endpoint_mut() = from_some.to_string().into();

    assert_eq!(builder.endpoint(), Some(from_some.into()));

    // This is not intended to be an exhaustive test. We just want to show
    // that you can mutate pieces of the returned struct.
    assert_ne!(builder.events(), None);
    let exception_error_class = "test_mutable_getters() error class".to_string();
    let event_context = "test_mutable_getters() event context".to_string();
    let stack_trace_file = "test_mutable_getters() stack trace file".to_string();
    let stack_trace_line_number = 128;
    let stack_trace_method = "test_mutable_getters() stack trace method".to_string();
    let test_events: Vec<Event> = [Event::builder().set_exceptions(
        Exception::builder()
        .set_error_class(exception_error_class)
        .set_stack_trace(
            StackTrace::builder()
            .set_file(stack_trace_file)
            .set_line_number(stack_trace_line_number)
            .set_method(stack_trace_method).build().unwrap()
        )
        .build().unwrap()
    )
    .set_context(event_context)
    .build().unwrap()].into();

    match builder.events_mut() {
        Some(events) => {
            *events = test_events.clone();
        },
        None => assert_eq!(true, false, "Unexpected None in events_mut().")
    }
    assert_eq!(builder.events(), Some(test_events))
}
