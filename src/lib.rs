#[cfg(any(feature = "error-client", feature = "session-client"))]
pub mod common;
#[cfg(feature = "error-client")]
pub mod error;
// pub use crate::error::payload::events::enums::severity::Severity;
#[cfg(feature = "session-client")]
pub mod session;
// mod main;



mod test {
    #[cfg(test)]
    pub mod test_utility {
        use std::collections::HashMap;
        use crate::{common::builder::client_builder_internal::ClientBuilder, error::{error_client_builder_internal::ErrorClientBuilderInternal, payload::{events::{app::App as EventsApp, breadcrumb::Breadcrumb, enums::{breadcrumb_type::BreadcrumbType, runtime_type::RuntimeType, severity::Severity}, event::EventBuilder, exception::Exception, stack_trace::StackTrace, stack_trace_code::StackTraceCode}, notifier::dependency::Dependency, Event, Notifier as ErrorNotifier}}, session::{payload::{app::App as SessionApp, device::{Device, RuntimeVersion}, notifier::Notifier as SessionNotifier, session_count::SessionCount, sessions::{Session, User}}, session_client_builder_internal::SessionClientBuilderInternal}};
        use url::Url;
        
        pub fn get_error_client_builder() -> ErrorClientBuilderInternal {
            /*
             * API keys
             * API_KEY - MerchantAccess
             * API_KEY - market-information-api-rust
             * API_KEY - lemon-bugsnag-rs, created specifically for this project
             */
            let mut cb = ClientBuilder::error();
            cb.set_host("notify.bugsnag.com")
                .set_scheme("https")
                .set_api_key("API_KEY");
            cb.set_notifier(
                ErrorNotifier::builder()
                    .set_name("Our client test")
                    .set_version("0.1.0")
                    .set_url(Url::parse("https://dev.null/").unwrap())
                    .set_dependencies(
                        Some([
                            Dependency::builder()
                            .set_name("Dependency name")
                            .set_version("Dependency version")
                            .set_url(Url::parse("http://dependency.dev").unwrap().as_str())
                            .build().unwrap()
                        ].into())
                    )
                    .build().unwrap()
            )
            .set_events(
                [
                    Event::builder()
                        .set_app(
                            EventsApp::builder().set_version("").set_version_code(1).build()
                        )
                        .set_exceptions(
                            Exception::builder()
                            .set_error_class("Exception name goes here")
                            .set_message("This is an error message")
                            .set_stack_trace(
                                StackTrace::builder()
                                    .set_file("this is the file the error occurred in")
                                    .set_line_number(42)
                                    .set_column_number(128)
                                    .set_method("method_name()")
                                    .set_in_project(true)
                                    .set_code(
                                        StackTraceCode::from(
                                            &[
                                                (2, "This is the code on line 2"),
                                                (4, "This is the code on line 4"),
                                                (6, "This is the code on line 2"),
                                                (8, "This is the code on line 4"),
                                                (10, "This is the code on line 2"),
                                                (12, "This is the code on line 4"),
                                            ][..]
                                        )
                                    )
                                    .set_frame_address("0x00BFD60000")
                                    .set_load_address ("0x0000000000")
                                    .set_is_lr(false)
                                    .set_is_pc(false)
                                    .set_symbol_address("0x00bb00bbdd")
                                    .set_macho_file("we don't have this nosnense")
                                    .set_macho_load_address("0x00ffff00dd")
                                    .set_macho_uuid("asdffdsaqwerrewq")
                                    .set_macho_vm_address("Come on, now")
                                    .set_code_identifier("this is probably going to be a hash of the binary or something")
                                    .build().unwrap()
                            )
                            .set_runtime_type(RuntimeType::Go)
                            .build().unwrap()                    
                        )
                        .set_breadcrumbs(
                            [
                                Breadcrumb::builder()
                                    .set_timestamp("Right now")
                                    .set_name("This is the name of a breadcrumb")
                                    .set_breadcrumb_type(BreadcrumbType::Navigation)
                                    .set_metadata(Some(HashMap::new()))
                                    .build().unwrap()
                            ].to_vec()
                        )
                        .set_meta_data(HashMap::from([("key", "value")]))
                        .set_severity(Severity::Info)
                        .build().unwrap()
                ].to_vec()
            );
        
            cb
        }
        
        pub fn get_session_client_builder() -> SessionClientBuilderInternal {
            let mut cb = ClientBuilder::session();
        
            // TODO: Using the same API key as error API here, but are keys for both API the same?
            cb
                .set_host("sessions.bugsnag.com")
                .set_scheme("https")
                .set_api_key("API_KEY");
            cb
                .set_notifier(
                    SessionNotifier::builder()
                        .set_name("Session Notifier Test")
                        .set_url(Url::parse("https://dev.null/").unwrap().as_str())
                        .set_version("2.4.8")
                        .build().unwrap()
                ).set_app(
                    SessionApp::builder()
                        .set_app_type("Rails Test App")
                        // .set_bundle_version("123")
                        .set_code_bundle_id("1-2-3")
                        .set_release_stage("production")
                        .set_version("1.2.4")
                        .set_version_code(123)
                        .build()
                ).set_device(
                    Device::builder()
                        .set_hostname("Test host")
                        .set_id("f4sc79aC709")
                        .set_jailbroken(true)
                        .set_manufacturer("Linux")
                        .set_model("iPad 4")
                        .set_model_number("ABC")
                        .set_os_name("iOS")
                        .set_os_version("14.4.1")
                        .set_runtime_versions(
                            RuntimeVersion::builder()
                            .set_android_api_level("1.0.0")
                            .set_bottle("1.0.0")
                            .set_celery("1.0.0")
                            .set_clang_version("1.0.0")
                            .set_cocos2dx("1.0.0")
                            .set_delayed_job("1.0.0")
                            .set_django("1.0.0")
                            .set_dotnet("1.0.0")
                            .set_dotnet_api_compatibility("1.0.0")
                            .set_dotnet_clr("1.0.0")
                            .set_dotnet_scripting_runtime("1.0.0")
                            .set_event_machine("1.0.0")
                            .set_flask("1.0.0")
                            .set_gin("1.0.0")
                            .set_go("1.0.0")
                            .set_java_type("1.0.0")
                            .set_java_version("1.0.0")
                            .set_jruby("1.0.0")
                            .set_laravel("1.0.0")
                            .set_lumen("1.0.0")
                            .set_magento("1.0.0")
                            .set_mailman("1.0.0")
                            .set_martini("1.0.0")
                            .set_negroni("1.0.0")
                            .set_node("1.0.0")
                            .set_os_build("1.0.0")
                            .set_php("1.0.0")
                            .set_python("1.0.0")
                            .set_que("1.0.0")
                            .set_rack("1.0.0")
                            .set_rails("1.0.0")
                            .set_rake("1.0.0")
                            .set_react_native("1.0.0")
                            .set_react_native_js_engine("1.0.0")
                            .set_resque("1.0.0")
                            .set_revel("1.0.0")
                            .set_ruby("1.0.0")
                            .set_shoryoken("1.0.0")
                            .set_sidekiq("1.0.0")
                            .set_silex("1.0.0")
                            .set_sinatra("1.0.0")
                            .set_spring_boot("1.0.0")
                            .set_spring_framework("1.0.0")
                            .set_swift("1.0.0")
                            .set_symfony("1.0.0")
                            .set_tornado("1.0.0")
                            .set_unity("1.0.0")
                            .set_unity_scripting_backend("1.0.0")
                            .set_wordpress("1.0.0")
                            .build()
                        )
                        .set_user_agent("Fake user agent")
                        .build()
                )
                // The payload can only contain one of sessions and sessiopn_counts.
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
                .set_session_counts(
                    Some([
                        SessionCount::builder()
                            .set_sessions_started(7)
                            .set_started_at("12:00:00")
                            .build().unwrap(),
                        SessionCount::builder()
                            .set_sessions_started(1)
                            .set_started_at("12:10:00")
                            .build().unwrap()
                    ].into())
                )
            ;
        
            cb
        }
        
        #[allow(dead_code)]
        pub fn get_event_builder() -> EventBuilder {
            let mut event_builder = EventBuilder::default();
            let mut exception_builder = Exception::builder();
            exception_builder.set_error_class("get_event_builder exception");
        
            let mut stack_trace_builder = StackTrace::builder();
            stack_trace_builder.set_file("File");
            stack_trace_builder.set_line_number(2);
            stack_trace_builder.set_method("get_event_builder()");
            exception_builder.set_stack_trace(stack_trace_builder.build().unwrap());
        
            event_builder.set_exceptions(exception_builder.build().unwrap());
            
            event_builder
        }
        
        #[allow(dead_code)]
        pub fn extract_event_at_index(
            client_builder: &ErrorClientBuilderInternal,
            index: usize
        ) -> Event {
            let events = client_builder.events().unwrap();
            let event = events.get(index).unwrap().to_owned();
            
            event
        }
    }
}
