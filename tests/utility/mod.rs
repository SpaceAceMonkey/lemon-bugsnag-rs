use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;

#[cfg(feature = "session-client")]
use chrono::Timelike;
#[cfg(feature = "session-client")]
use lemon_bugsnag_rs::session::{
    payload::{
        app::App as SessionApp,
        device::{Device, RuntimeVersion},
        notifier::Notifier as SessionNotifier,
        session_counts::session_count::SessionCount,
    },
    session_client_builder::SessionClientBuilder,
};

#[cfg(feature = "error-client")]
use std::collections::HashMap;
#[cfg(feature = "error-client")]
use lemon_bugsnag_rs::error::{
    error_client_builder::ErrorClientBuilder,
    payload::{
        events::{
            app::App as EventsApp,
            breadcrumb::Breadcrumb,
            enums::{
                breadcrumb_type::BreadcrumbType, runtime_type::RuntimeType, severity::Severity,
            },
            exception::Exception,
            stack_trace::StackTrace,
            stack_trace_code::StackTraceCode,
        },
        notifier::dependency::Dependency,
        Event, Notifier as ErrorNotifier,
    },
};

#[cfg(feature = "error-client")]
#[allow(dead_code)]
pub fn get_error_client_builder() -> ErrorClientBuilder {
    /*
     * API keys
     * API_KEY - MerchantAccess
     * API_KEY - market-information-api-rust
     * API_KEY - lemon-bugsnag-rs, created specifically for this project
     */
    let mut cb = ClientBuilder::error();

    // Creating Stack Trace code here as it's a HashMap
    let mut test_code_map: HashMap<usize, String> = HashMap::new();
    test_code_map.insert(1, "Error".into());
    test_code_map.insert(2, "Another Error".to_string());

    cb.set_host("notify.bugsnag.com")
        .set_scheme("https")
        .set_api_key("API_KEY");
    cb.set_notifier(
        // TODO: Verify the assert_eq test is good for session/payload/notifier/. It's not picked up by compiler unless optional builder flag is turned on
        ErrorNotifier {
            name: "Name".to_string(),
            version: "Version".to_string(),
            url: "Url".to_string(),
            dependencies: Some([
                Dependency {
                    name: "Dependency 1".to_string(),
                    version: "Dependency 1 version".to_string(),
                    url: "Dependency 1 url".to_string()
                },
                Dependency {
                    name: "Dependency 2".to_string(),
                    version: "Dependency 2 Version".to_string(),
                    url: "Dependency 2 Url".to_string()
                },
            ].to_vec())
        }
    )
    .set_events(
        [
            Event {
                app: Some(EventsApp {
                    id: None
                    , version: Some("Test Event Version 2".to_string())
                    , version_code: Some(1)
                    , bundle_version: None
                    , code_bundle_id: None
                    , build_uuid: None
                    , release_stage: None
                    , app_type: None
                    , dsym_uuids: None
                    , duration: None
                    , duration_in_foreground: None
                    , in_foreground: None
                    , is_launching: None
                    , binary_arch: None
                    , running_on_rosetta: None 
                })
                , breadcrumbs: Some([Breadcrumb {
                    timestamp: "Right now".to_string()
                    , name: "This is the name of a breadcrumb".to_string()
                    , breadcrumb_type: BreadcrumbType::Navigation
                    , meta_data: Some([
                        ("Metadata key one".to_string()
                        , "Metadata value one".to_string()),
                        ("Metadata key two".to_string()
                        , "Metadata value two".to_string())
                    ].into()) }].to_vec())
                , context: None
                , device: None
                , exceptions: [Exception { error_class: "Exception name goes here".to_string()
                , message: Some("This is an error message".to_string())
                , stack_trace: [
                    StackTrace {
                    file: "this is the file the error occurred in".to_string()
                    , line_number: 42
                    , column_number: Some(128)
                    , method: "method_name()".to_string()
                    , in_project: Some(true)
                    , code: Some(StackTraceCode { 
                        code: [
                            (10, "This is the code on line 2".to_string())
                            , (2, "This is the code on line 2".to_string())
                            , (6, "This is the code on line 2".to_string())
                            , (4, "This is the code on line 4".to_string())
                            , (8, "This is the code on line 4".to_string())
                            , (12, "This is the code on line 4".to_string())
                        ].into()
                    })
                    , frame_address: Some("0x00BFD60000".to_string())
                    , load_address: Some("0x0000000000".to_string())
                    , is_lr: Some(false)
                    , is_pc: Some(false)
                    , symbol_address: Some("0x00bb00bbdd".to_string())
                    , macho_file: Some("we don't have this nosnense".to_string())
                    , macho_load_address: Some("0x00ffff00dd".to_string())
                    , macho_uuid: Some("asdffdsaqwerrewq".to_string())
                    , macho_vm_address: Some("Come on, now".to_string())
                    , code_identifier: Some("this is probably going to be a hash of the binary or something".to_string())
                }].to_vec()
                , runtime_type: Some(RuntimeType::Go) }].to_vec()
                , feature_flags: None
                , grouping_hash: None
                , meta_data: Some([
                    ("Metadata key one".to_string()
                    , "Metadata value one".to_string()),
                    ("Metadata key two".to_string()
                    , "Metadata value two".to_string())
                ].into())
                , project_packages: None
                , request: None
                , session: None
                , severity: Some(Severity::Info)
                , severity_reason: None
                , threads: None
                , unhandled: None
                , user: None
            }
        ].to_vec()
    );

    cb
}

#[cfg(feature = "session-client")]
#[allow(dead_code)]
pub fn get_session_client_builder() -> SessionClientBuilder {
    use url::Url;
    
    let mut cb = ClientBuilder::session();

    // TODO: Using the same API key as error API here, but are keys for both API the same?
    cb.set_host("sessions.bugsnag.com")
        .set_scheme("https")
        .set_api_key("API_KEY");
    cb.set_notifier(
        SessionNotifier {
            name: "Session Notifier Test".to_string(),
            version: "2.4.8".to_string(),
            url: Some(Url::parse("https://dev.null/").unwrap().to_string())
        }
    )
    .set_app(
        SessionApp {
            app_type: Some("Test App Type".into()),
            release_stage: Some("Dev".into()),
            version: Some("1.0.1".into()),
            version_code: None,
            bundle_version: Some("1.0.2".into()),
            code_bundle_id: Some("1.0.3".into())
        }
    )
    .set_device(
        Device {
            hostname: Some("Test host".into()),
            id: Some("f4sc79aC709".into()),
            manufacturer: Some("Linux".into()),
            model: Some("iPad 4".into()),
            model_number: Some("ABC".into()),
            jailbroken: true.into(),
            os_name: Some("iOS".into()),
            os_version: Some("14.4.2".into()),
            user_agent: Some("Fake user agent".into()),
            runtime_versions: Some(RuntimeVersion {
                android_api_level: Some("1.0.0".to_string()),
                bottle: Some("2.0.0".to_string()),
                celery: Some("3.0.0".to_string()),
                clang_version: Some("4.0.0".to_string()),
                cocos2dx: Some("5.0.0".to_string()),
                delayed_job: Some("6.0.0".to_string()),
                django: Some("7.0.0".to_string()),
                dotnet: Some("8.0.0".to_string()),
                dotnet_api_compatibility: Some("1.0.0".to_string()),
                dotnet_clr: Some("9.0.0".to_string()),
                dotnet_scripting_runtime: Some("1.0.0".to_string()),
                event_machine: Some("10.0.0".to_string()),
                flask: Some("11.0.0".to_string()),
                gin: Some("12.0.0".to_string()),
                go: Some("13.0.0".to_string()),
                java_type: Some("14.0.0".to_string()),
                java_version: Some("15.0.0".to_string()),
                jruby: Some("16.0.0".to_string()),
                laravel: Some("17.0.0".to_string()),
                lumen: Some("18.0.0".to_string()),
                magento: Some("19.0.0".to_string()),
                mailman: Some("20.0.0".to_string()),
                martini: Some("21.0.0".to_string()),
                negroni: Some("22.0.0".to_string()),
                node: Some("23.0.0".to_string()),
                os_build: Some("24.0.0".to_string()),
                php: Some("25.0.0".to_string()),
                python: Some("26.0.0".to_string()),
                que: Some("27.0.0".to_string()),
                rack: Some("28.0.0".to_string()),
                rails: Some("29.0.0".to_string()),
                rake: Some("30.0.0".to_string()),
                react_native: Some("31.0.0".to_string()),
                react_native_js_engine: Some("32.0.0".to_string()),
                resque: Some("33.0.0".to_string()),
                revel: Some("34.0.0".to_string()),
                ruby: Some("35.0.0".to_string()),
                shoryoken: Some("36.0.0".to_string()),
                sidekiq: Some("37.0.0".to_string()),
                silex: Some("38.0.0".to_string()),
                sinatra: Some("39.0.0".to_string()),
                spring_boot: Some("40.0.0".to_string()),
                spring_framework: Some("41.0.0".to_string()),
                swift: Some("42.0.0".to_string()),
                symfony: Some("43.0.0".to_string()),
                tornado: Some("44.0.0".to_string()),
                unity: Some("45.0.0".to_string()),
                unity_scripting_backend: Some("46.0.0".to_string()),
                wordpress: Some("47.0.0".to_string()),
            })
        }
    )
    // The payload can only contain one of sessions and session_counts.
    // If both are present, no data will be registered by BugSnag.
    // .set_sessions(
    //     Some([
    //         Session::builder()
    //             .set_id("123abc")
    //             .set_started_at("12:00:00")
    //             .set_user(
    //                 User::builder()
    //                     .set_email("abc@yahoo.com")
    //                     .set_id("123")
    //                     .set_name("Jonh Doe")
    //                     .build()
    //             )
    //             .build().unwrap()
    //     ].into())
    // )
    .set_session_counts_from_vec(
        vec![
            SessionCount {
                sessions_started: 7,
                started_at: chrono::Utc::now().with_minute(10).unwrap(),
            },
            SessionCount {
                sessions_started: 1,
                started_at: chrono::Utc::now().with_minute(20).unwrap(),
            }
        ]
    );

    cb
}

#[cfg(feature = "optional-builders")]
#[cfg(feature = "error-client")]
use lemon_bugsnag_rs::error::payload::events::event::EventBuilder;
#[cfg(all(feature = "error-client", feature = "optional-builders"))]
#[allow(dead_code)]
pub fn get_event_builder() -> EventBuilder {
    let mut event_builder = EventBuilder::default();

    let stack_trace = StackTrace {
        file: "File".into(),
        line_number: 2,
        method: "get_event_builder()".into(),
        ..Default::default()
    };

    let exception = Exception {
        error_class: "get_event_builder exception".into(),
        message: Some("An exception has occurred.".into()),
        stack_trace: [stack_trace].to_vec(),
        runtime_type: None,
    };

    event_builder.set_exceptions([exception].to_vec());

    event_builder
}

#[cfg(feature = "error-client")]
#[allow(dead_code)]
pub fn extract_event_at_index(client_builder: &ErrorClientBuilder, index: usize) -> Event {
    let events = client_builder.events().unwrap();
    let event = events.get(index).unwrap().to_owned();

    event
}
