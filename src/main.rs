use std::{collections::HashMap, rc::Rc, borrow::BorrowMut};

use bs_builder::{bs_client_builder::BsClientBuilder, bs_backend_builder_trait::BsBackendBuilderTrait};
use bs_client::{bs_client_trait::BsClientTrait};
use bs_event::{bs_notifier_builder::BsNotifierBuilder, bs_event_error_exception_builder::BsEventErrorExceptionBuilder};
use reqwest::Url;
use rustls::client;

use crate::{bs_client::bs_client_type::BsClientType, bs_builder::bs_client_builder_options::BsClientBuilderOptions, bs_event::{bs_event_stack_trace_builder::BsEventStackTraceBuilder, bs_event_stack_trace_code::BsEventStackTraceCode}};

mod bs_client;
mod bs_builder;
mod bs_error;
mod bs_event;
mod bs_common;

pub fn main() {
    // client_builder.

    // client_builder.
    let mut notifier = BsNotifierBuilder::default();
    notifier.set_name("market-information-api-rust").set_url("http://our.url").set_version("1.0.0");
    let notifier = notifier.build().unwrap();

    let mut exception = BsEventErrorExceptionBuilder::default();
    // exception.

    let b = test_async();
}

pub async fn test_async() -> Option<i32> {
    Some(128)
}

// pub fn add(left: usize, right: usize) -> usize {
//     left + right
// }

#[cfg(test)]
mod tests {
    use crate::{bs_event::{bs_notifier::BsNotifier, bs_notifier_dependencies::BsNotifierDependencies, bs_event_error::BsEventError, bs_event_error_exception::BsEventErrorException, bs_event_stack_trace::BsEventStackTrace, bs_enum_event_runtime_type::BsEnumEventRuntimeType, bs_event_error_breadcrumb::BsEventErrorBreadcrumb, bs_enum_event_error_breadcrumb_type::BsEnumEventErrorBreadcrumbType, bs_app::BsApp, bs_event_error_app::BsEventErrorApp}, bs_builder::bs_client_builder_internal::BsClientErrorBuilderInternal};

    use super::*;

    // #[test]

    fn get_error_client_builder() -> BsClientErrorBuilderInternal {
        // let mut api = bugsnag::Bugsnag::new("API_KEY", "2.2.2");
        // api.set_app_info(Some("4.4.4"),
        //              Some("development"),
        //              Some("rust"));
        // api.notify("some other target", "This is another message from the rust bugsnag api.")
        //     .severity(bugsnag::Severity::Error);
    

        /*
         * API keys
         * API_KEY - MerchantAccess
         * API_KEY - market-information-api-rust
         * API_KEY - lemon-bugsnag-rs, created specifically for this project
         */
        let mut cb = BsClientBuilder::error();
        cb.set_host("notify.bugsnag.com".into()).set_scheme("https".into());
        cb.set_api_key("API_KEY".into())
        .set_notifier(
            BsNotifier::builder()
                .set_name("Our client test")
                .set_version("2.0")
                .set_url(Url::parse("https://dev.null/").unwrap())
                .set_dependencies(
                    Some([
                        BsNotifierDependencies::builder()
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
                BsEventError::builder()
                    .set_app(
                        BsEventErrorApp::default()
                    )
                    .set_exceptions(
                        [
                            BsEventErrorException::builder()
                            .set_error_class("Exception name goes here".into())
                            .set_message("This is an error message".into())
                            .set_stack_trace(
                                [
                                    BsEventStackTrace::builder()
                                        .set_file("this is the file the error occurred in")
                                        .set_line_number(42)
                                        .set_column_number(128)
                                        .set_method("method_name()")
                                        .set_in_project(true)
                                        .set_code(
                                            BsEventStackTraceCode::from(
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
                                ].into()
                            )
                            .set_runtime_type(BsEnumEventRuntimeType::Go)
                            .build().unwrap()
                        ].into()
                    )
                    .set_breadcrumbs(
                        [
                            BsEventErrorBreadcrumb::builder()
                                .set_timestamp("Right now")
                                .set_name("This is the name of a breadcrumb")
                                .set_breadcrumb_type(BsEnumEventErrorBreadcrumbType::Navigation)
                                .set_metadata(Some(HashMap::new()))
                                .build().unwrap()
                        ]
                    )
                    .build().unwrap()
            ].into()
        );
        
        cb
    }
    
    use bs_client::bs_client_trait::BsClientTraitSync;
    #[test]
    pub fn test_request_sync() {
        let mut rq = get_error_client_builder().reqwest().sync().build().unwrap();
        // println!("Payload: {:?}", serde_json::to_string(&rq.payload));
        let result = rq.send();

        match result {
            Ok(_) => {
                println!("Payload sent successfully.");
            },
            Err(error) => {
                println!("Encountered error type {}", error);
            },
        }
    }

    #[cfg(feature="async")]
    #[tokio::test]
    async fn test_request_async() {
        let mut builder = get_error_client_builder();
        // let b = get_error_client_builder().notifier().unwrap().name = "asdf".into();
        // let mut b = builder.notifier().unwrap().clone();
        // b.name = "Test Exception Async".into();
        // builder.set_notifier(b);
        let mut e = builder.events().clone().unwrap();
        let mut ee = e.get(0).unwrap().to_owned();
        let mut x = ee.exceptions.get(0).unwrap().to_owned();
        x.message = Some("Looks like we made it.".into());
        x.error_class = "Exception from async test".into();
        ee.exceptions.insert(0, x);
        e.insert(0, ee);
        builder.set_events(e);
        // println!("Payload: {:?}", serde_json::to_string(&rq.payload));
        // let result = rq.send();
        let mut rq = builder.reqwest().build().unwrap();
        let result = rq.send_async();

        match result.await {
            Ok(_) => {
                println!("Async payload sent successfully.");
            },
            Err(error) => {
                println!("Encountered error type {}", error);
            },
        }
    }
}
