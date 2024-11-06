#![cfg_attr(docsrs, feature(doc_cfg))]

// ToDo: Document the fact that any new backends and/or clients must add
// themselves to this cfg() guard.
#[cfg(any(
    all(
        feature = "ureq"
        , feature = "sync"
        , any(feature = "error-client", feature = "session-client")
    ),
    all(
        feature = "reqwest"
        , any(feature = "error-client", feature = "session-client")
        , any(feature = "sync", feature = "async")
        )
))]
#[path = ""]
pub mod at_least_one_client {
    /// Includes structs and trait common to all builders and clients.
    ///
    /// # Example Imports
    /// ```
    /// use lemon_bugsnag_rs::common::{
    ///     builder,
    ///     client,
    /// #    // Cobbler is relevant for development within the crate, however 
    /// #    // users of the library do not need to directly use cobbler.
    /// #    // cobbler, 
    ///     error,
    ///     traits
    /// };
    /// ```
    pub mod common;
    #[cfg(feature = "error-client")]
    /// Contains structs and enums used for BugSnag error-reporting API
    /// builders, clients, and payloads.
    /// 
    /// # Example Imports
    /// ```
    /// use lemon_bugsnag_rs::error::{
    ///     error_client_builder,
    ///     payload,
    ///     reqwest,
    ///     ureq
    /// };
    /// ```
    pub mod error;
    #[cfg(feature = "session-client")]
    /// Contains structs and enums used for BugSnag sessions API builders,
    /// clients, and payloads.
    ///  
    /// # Example Imports
    /// ```
    /// use lemon_bugsnag_rs::session::{
    ///     payload,
    ///     reqwest,
    ///     session_client_builder,
    ///     ureq,
    /// };
    /// ```
    pub mod session;
}

// This will break if the cfg() guard for at_least_one_client is not satisfied.
pub use at_least_one_client::*;

// pub fn test_error() -> Box<dyn std::error::Error> {
//     let en: common::builder::error::BuilderError = common::builder::error::BuilderError::MissingField(
//         "Just testing"
//         , Vec::new()
//     );
// }


#[cfg(test)]
mod test {
    pub mod test_utility {
        use std::collections::HashMap;
        use crate::{common::builder::client_builder::ClientBuilder, error::{error_client_builder::ErrorClientBuilder, payload::{events::{app::App as EventsApp, breadcrumb::Breadcrumb, enums::{breadcrumb_type::BreadcrumbType, runtime_type::RuntimeType, severity::Severity}, event::EventBuilder, exception::Exception, stack_trace::StackTrace, stack_trace_code::StackTraceCode}, notifier::dependency::Dependency, Event, Notifier as ErrorNotifier}}};
        use url::Url;
        
        pub fn get_error_client_builder() -> ErrorClientBuilder {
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
            client_builder: &ErrorClientBuilder,
            index: usize
        ) -> Event {
            let events = client_builder.events().unwrap();
            let event = events.get(index).unwrap().to_owned();
            
            event
        }
    }
}
