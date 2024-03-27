use std::collections::HashMap;

use lemon_bugsnag_rs::{client::builder::{ClientBuilder, ErrorClientBuilderInternal}, event::{self, enums::runtime_type::RuntimeType, error_payload::{app::App, breadcrumb::Breadcrumb, enums::breadcrumb_type::BreadcrumbType, error::{Event, EventBuilder}, exception::{self, Exception, ExceptionBuilder}}, notifier::Notifier, notifier_dependencies::NotifierDependencies, stack_trace::{self, StackTrace, StackTraceBuilder}, stack_trace_code::StackTraceCode}};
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
        .set_scheme("https");
    cb.set_api_key("API_KEY")
    .set_notifier(
        Notifier::builder()
            .set_name("Our client test")
            .set_version("2.0")
            .set_url(Url::parse("https://dev.null/").unwrap())
            .set_dependencies(
                Some([
                    NotifierDependencies::builder()
                    .set_name("Dependency name")
                    .set_version("Dependency version")
                    .set_url(Url::parse("http://dependency.dev").unwrap())
                    .build().unwrap()
                ].into())
            )
            .build().unwrap()
    )
    .set_events(
        [
            Event::builder()
                .set_app(
                    App::default()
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
                .set_severity(event::event_severity::EventSeverity::Info)
                .build().unwrap()
        ].to_vec()
    );

    cb
}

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

pub fn extract_event_at_index(
    client_builder: &ErrorClientBuilderInternal,
    index: usize
) -> Event {
    let events = client_builder.events().unwrap();
    let event = events.get(index).unwrap().to_owned();
    
    event
}