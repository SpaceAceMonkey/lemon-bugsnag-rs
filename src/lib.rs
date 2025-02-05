#![cfg_attr(docsrs, feature(doc_cfg))]

//! The lemon-bugsnag-rs crate offers developers a low-friction way to interface
//! with the BugSnag error-reporting and sessions APIs.
//! 
//! Goals:
//! - Low friction and ease of use.
//!     - This crate should offer little resistance to implementation for users
//!     at all skill and experience levels.
//!     - This crate should require no specialized knowledge of Rust, the
//!     BugSnag API, hardware, etc. A user with the ability to write a Hello
//!     World Rust application and skim the BugSnag documentation should be able
//!     to have this crate working and delivering payloads in a matter of
//!     minutes. We've even tried to reduce that second burden as much as possible.
//!     - As part of this goal, we have created builders that allow the user
//!     to elide the burden of turning their Strings into &strs, explicitly
//!     wrapping arguments in [Option]s, manually creating vectors for single
//!     items, and so on.
//! - Flexibility.
//!     - In addition to some of the ease-of-use considerations which cross
//!     into this domain, we have also done our best to create a structure
//!     of features that allows the user of this library significant control
//!     over which non-critical code is compiled into their final product.
//!     Features such as `optional-builders` and `convenience-intos` allow
//!     users to exchange ease of use and flexibility for tighter control over
//!     this library's footprint.
//! - Thorough documentation. Thoooorough.
//!     - We tested and documented setters and getters. Big whoop. Wanna fight
//!     about it?
//!     - We set a goal of 100% documentation and 100% test coverage, and we
//!     stuck to it. This means we had to write some pretty awkward code, and
//!     there is a lot of repetition, but we feel good knowing that we've done
//!     all we can to help developers dive in and get started using this
//!     library.
//! - Code organization tightly coupled with usage.
//!     - We completely restructured the code three or four times. Frankly,
//!     we're still not 100% satisfied with this. We built the structures to
//!     reflect the BugSnag API payload 1:1, but that led to the user have to
//!     write an awful lot of `use` statements, since everything was so
//!     heavily segmented. We tried to alleviate this somewhat by flattening
//!     the larger payload structs, but I personally find this to be
//!     unsatisfying, as it breaks the 1:1 relationship between the file
//!     structure and the payload structure. This can be considered a work
//!     in progress, with some chance of the file structure changing at some
//!     point in this library's lifetime.
//! - Consistency.
//!     - Switching from synchronous to asynchronous, or from sessions to
//!     error-reporting, or from Reqwest to Ureq, should be as close to
//!     seemless as possible. The APIs for all variations of API, backend,
//!     and blocking/non-blocking should differ only where absolutely
//!     necessary.
//! 
//! Things that still need doing:
//!     - Develop a style guide for ourselves and for contributers. Currently,
//!     we have a mix of trailing commas, leading commas, lines that are too
//!     long, and other styling issues.
//!     - Develop a guide for contributors.
//!     - We're not entirely thrilled with the `blocking` and `non_blocking`
//!     idioms we used since we can't use `async` as a function name. This is
//!     currently in an in-between state, where the traits and structs have
//!     `Sync` and `Async` in their name, but the functions are use the
//!     `blocking()` and `non_blocking()` names. We need to either come up
//!     with a third solution we like better, or consider standardizing
//!     everything to use the blocking/non_blocking nomenclature.
//! 
//! # Examples
//! 
//! *The quickest starts.*
//! 
//! Error API, asynchronous client.
//! 
//! ```
//! use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
//! // This brings the `non_blocking()` function  of DeciderTraitAsync into
//! // scope. DeciderTraitSync and DeciderTraitAsync are the functions that
//! // allow you to choose whether you want a blocking or non-blocking client.
//! // This is required even if your chosen networking backend only offers one
//! // or the other.
//! use lemon_bugsnag_rs::common::traits::decider_trait_async::DeciderTraitAsync;
//! // This brings into scope the `build()` function of
//! // `BackendBuilderTraitAsync,` which is implemented by the builders that
//! // create and configure the asynchronous networking client you will use to
//! // send your BugSnag payload.
//! use lemon_bugsnag_rs::common::traits::backend_builder_trait_async::BackendBuilderTraitAsync;
//! // Provides the `send()` function for asynchronous backend clients.
//! use lemon_bugsnag_rs::common::traits::client_trait_async::ClientTraitAsync;
//! 
//! // Start by retrieving a builder for BugSnag error-reporting API clients.
//! let mut cb = ClientBuilder::error();
//! 
//! cb.configure(
//!     "Your API key goes here",
//!     // An arbitrary string declaring an error class for this payload.
//!     "An error class for your message",
//!     "The error message you wish to record",
//!     // A string to identify the source of the error report. For example,
//!     // "Company Name mobile app," "web API," or, "lemon-bugsnag-rs," depending
//!     // on how you want to track errors.
//!     "Notifier name",
//!     "Notifier version",
//!     // Optional. Used to provide information about the language, libraries,
//!     // and frameworks used by the application reporting the error.
//!     "Rust 1.82.0 with lemon-bugsnag-rs",
//!     // Release stage of application reporting the error.
//!     "dev"
//! );
//! 
//! // Choose the `Reqwest` backend, which is the only currently-implemented
//! // networking backend that supports asynchromous operations. If additional
//! // asynchronous backends are implemented in the future, you would select
//! // one of them by replacing reqwest() with the appropriate backend name.
//! let mut client = cb.reqwest().non_blocking().build().unwrap();
//! 
//! // Send your payload. This must be done from an async context, such as
//! // an async function, or using `block_on()` or the equivalent from an
//! // async runtime.
//! # #[cfg(norun)]
//! match client.send().await {
//!     Ok(response) => {
//!         // Looks good. Do stuff.
//!     },
//!     Err(error) => {
//!         // A bummer has happened. Handle it.
//!     },
//! }
//! ```
//! 
//! Error API, synchronous client.
//! 
//! ```
//! use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
//! // This brings the `non_blocking()` function  of DeciderTraitSync into
//! // scope. DeciderTraitSync and DeciderTraitAsync are the functions that
//! // allow you to choose whether you want a blocking or non-blocking client.
//! // This is required even if your chosen networking backend only offers one
//! // or the other.
//! use lemon_bugsnag_rs::common::traits::decider_trait_sync::DeciderTraitSync;
//! // This brings into scope the `build()` function of
//! // `BackendBuilderTraitSync,` which is implemented by the builders that
//! // create and configure the synchronous networking client you will use to
//! // send your BugSnag payload.
//! use lemon_bugsnag_rs::common::traits::backend_builder_trait_sync::BackendBuilderTraitSync;
//! // Provides the `send()` function for synchronous backend clients.
//! use lemon_bugsnag_rs::common::traits::client_trait_sync::ClientTraitSync;
//! 
//! // Start by retrieving a builder for BugSnag error-reporting API clients.
//! let mut cb = ClientBuilder::error();
//! 
//! cb.configure(
//!     "Your API key goes here",
//!     // An arbitrary string declaring an error class for this payload.
//!     "An error class for your message",
//!     "The error message you wish to record",
//!     // A string to identify the source of the error report. For example,
//!     // "Company Name mobile app," "web API," or, "lemon-bugsnag-rs," depending
//!     // on how you want to track errors.
//!     "Notifier name",
//!     "Notifier version",
//!     // Optional. Used to provide information about the language, libraries,
//!     // and frameworks used by the application reporting the error.
//!     "Rust 1.82.0 with lemon-bugsnag-rs",
//!     // Release stage of application reporting the error.
//!     "dev"
//! );
//! 
//! // Choose the `Reqwest` non-blocking backend.
//! let mut client = cb.reqwest().blocking().build().unwrap();
//! 
//! // Send your payload.
//! # #[cfg(norun)]
//! tokio::runtime::Builder::new_current_thread()
//!     .enable_all()
//!     .build()
//!     .expect("Failed to build current-thread runtime")
//!     .block_on(async {
//!         client.send().await;
//!         match client.send().await {
//!             Ok(response) => {
//!                 // Looks good. Do stuff.
//!             },
//!             Err(error) => {
//!                 // A bummer has happened. Handle it.
//!             }
//!         }
//!     }
//! );
//! ```
//! 
//! Sessions API, asynchronous client
//! 
//! ```
//! use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
//! // This brings the `non_blocking()` function  of DeciderTraitAsync into
//! // scope. DeciderTraitSync and DeciderTraitAsync are the functions that
//! // allow you to choose whether you want a blocking or non-blocking client.
//! // This is required even if your chosen networking backend only offers one
//! // or the other.
//! use lemon_bugsnag_rs::common::traits::decider_trait_async::DeciderTraitAsync;
//! // This brings into scope the `build()` function of
//! // `BackendBuilderTraitAsync,` which is implemented by the builders that
//! // create and configure the networking client you will use to send your
//! // BugSnag payload.
//! use lemon_bugsnag_rs::common::traits::backend_builder_trait_async::BackendBuilderTraitAsync;
//! // Provides the `send()` function for asynchronous backend clients.
//! use lemon_bugsnag_rs::common::traits::client_trait_async::ClientTraitAsync;
//! 
//! // Start by retrieving a builder for BugSnag error-reporting API clients.
//! let mut cb = ClientBuilder::session();
//! 
//! cb.configure(
//!     "Your API key goes here",
//!     // A string to identify the source of the error report. For example,
//!     // "Company Name mobile app," "web API," or, "lemon-bugsnag-rs," depending
//!     // on how you want to track errors.
//!     "A name to identify your application",
//!     "Notifier version",
//!     // Release stage of application reporting the error.
//!     "dev",
//!     "Application version",
//! );
//! 
//! // Choose the `Reqwest` backend, which supports asynchromous operations. If
//! // additional asynchronous backends are implemented in the future, you could
//! // select one of them by replacing reqwest() with the appropriate backend
//! // name.
//! let mut client = cb.reqwest().non_blocking().build().unwrap();
//! # #[cfg(norun)]
//! match client.send().await {
//!     Ok(response) => {
//!         // Looks good. Do stuff.
//!     },
//!     Err(error) => {
//!         // A bummer has happened. Handle it.
//!     },
//! }
//! ```
//! 
//! Sessions API, synchronous client using the
//! [Ureq](crate::session::ureq::client::blocking) backend.
//! 
//! ```
//! use lemon_bugsnag_rs::common::builder::client_builder::ClientBuilder;
//! // This brings the `blocking()` function  of DeciderTraitSync into
//! // scope. DeciderTraitSync and DeciderTraitAsync are the functions that
//! // allow you to choose whether you want a blocking or non-blocking client.
//! // This is required even if your chosen networking backend only offers one
//! // or the other.
//! use lemon_bugsnag_rs::common::traits::decider_trait_sync::DeciderTraitSync;
//! // This brings into scope the `build()` function of
//! // `BackendBuilderTraitSync,` which is implemented by the builders that
//! // create and configure the networking client you will use to send your
//! // BugSnag payload.
//! use lemon_bugsnag_rs::common::traits::backend_builder_trait_sync::BackendBuilderTraitSync;
//! // Provides the `send()` function for synchronous backend clients.
//! use lemon_bugsnag_rs::common::traits::client_trait_sync::ClientTraitSync;
//! 
//! // Start by retrieving a builder for BugSnag error-reporting API clients.
//! let mut cb = ClientBuilder::session();
//! 
//! cb.configure(
//!     "Your API key goes here",
//!                 // A string to identify the source of the error report. For example,
//!                 // "Company Name mobile app," "web API," or, "lemon-bugsnag-rs," depending
//!                 // on how you want to track errors.
//! "A name to identify your application",
//!     "Notifier version",
//!     
//!              // Release stage of application reporting the error.
//!             "dev",
//!     "Application version",
//! );
//! 
//! // Choose the `Reqwest` backend, which supports asynchromous operations. If
//! // additional asynchronous backends are implemented in the future, you could
//! // select one of them by replacing reqwest() with the appropriate backend name.
//! let mut client = cb.reqwest().blocking().build().unwrap();
//! 
//! # #[cfg(norun)]
//! let result = client.send();
//! # #[cfg(norun)]
//! if result.is_ok() {
//!     let response = result.unwrap();
//!     // Due to the way the Ureq clients are implemented, you will want to
//!     // check the HTTP response code to ensure you received the expected result.
//!     if response.status() != 200 {
//!         // Looks good. Do stuff.
//!     } else {
//!         // Possible 40x or 50x. Process as appropriate.
//!     }
//! } else {
//!     // A bummer has happened. Handle it.
//! }
//! ```
#[test]
pub fn blahtest() {
use crate::common::builder::client_builder::ClientBuilder;
// This brings the `non_blocking()` function  of DeciderTraitAsync into
// scope. DeciderTraitSync and DeciderTraitAsync are the functions that
// allow you to choose whether you want a blocking or non-blocking client.
// This is required even if your chosen networking backend only offers one
// or the other.
use crate::common::traits::decider_trait_sync::DeciderTraitSync;
// This brings into scope the `build()` function of
// `BackendBuilderTraitAsync,` which is implemented by the builders that
// create and configure the networking client you will use to send your
// BugSnag payload.
use crate::common::traits::backend_builder_trait_sync::BackendBuilderTraitSync;
// Provides the `send()` function for asynchronous backend clients.
use crate::common::traits::client_trait_sync::ClientTraitSync;

// Start by retrieving a builder for BugSnag error-reporting API clients.
let mut cb = ClientBuilder::session();

cb.configure(
    "Your API key goes here",
                // A string to identify the source of the error report. For example,
                // "Company Name mobile app," "web API," or, "lemon-bugsnag-rs," depending
                // on how you want to track errors.
"A name to identify your application",
    "Notifier version",
    
             // Release stage of application reporting the error.
            "dev",
    "Application version",
);

// Choose the `Reqwest` backend, which supports asynchromous operations. If
// additional asynchronous backends are implemented in the future, you could
// select one of them by replacing reqwest() with the appropriate backend name.
let mut client = cb.reqwest().blocking().build().unwrap();

let result = client.send();
if result.is_ok() {
    let response = result.unwrap();
    // Due to the way the Ureq clients are implemented, you will want to
    // check the HTTP response code to ensure you received the expected result.
    if response.status() != 200 {
        // Looks good. Do stuff.
    } else {
        // Possible 40x or 50x. Process as appropriate.
    }
} else {
    // A bummer has happened. Handle it.
}

// // Send your payload. This must be done from an async context, such as
// // an async function, or using `block_on()` or the equivalent from an
// // async runtime.
//    tokio::runtime::Builder::new_current_thread()
//    .enable_all()
//    .build()
//    .expect("Failed to build current-thread runtime")
//    .block_on(async {
//         match client.send().await {
//             Ok(response) => {
//                 if response.status() != 200 {
//                     // Looks good. Do stuff.
//                 } else {
//                     // Req
//                 }
//             },
//             Err(error) => {
//                 // A bummer has happened. Handle it.
//             },
//         }
//    });
}
/// Includes structs and trait common to all builders and clients.
///
/// # Example Imports
/// ```
/// use lemon_bugsnag_rs::common::{
///     builder,
///     client,
/// #    // // Cobbler is relevant for development within the crate, however 
/// #    // // users of the library do not need to directly use cobbler.
/// #    // cobbler, 
///     error,
///     traits
/// };
/// ```
pub mod common;
#[cfg_attr(docsrs, doc(cfg(feature = "error-client")))]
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
#[cfg_attr(docsrs, doc(cfg(feature = "session-client")))]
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

#[cfg(test)]
mod test {
    #[cfg(feature = "error-client")]
    pub mod test_error_utility {
        use crate::{common::builder::client_builder::ClientBuilder, error::payload::events::app::App};
        use crate::error::{
            error_client_builder::ErrorClientBuilder
            , payload::{
                events::{
                    breadcrumb::Breadcrumb
                    , enums::{
                        breadcrumb_type::BreadcrumbType
                        , runtime_type::RuntimeType
                        , severity::Severity
                    }
                    , exception::Exception
                    , stack_trace::StackTrace
                    , stack_trace_code::StackTraceCode
                }
                , notifier::dependency::Dependency
                , Event
                , Notifier as ErrorNotifier
            }
        };
        #[cfg(feature = "optional-builders")]
        use crate::error::payload::events::event::EventBuilder;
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
                .set_api_key(std::env::var(
                    "NAB_BUGSNAG_RS_API_KEY"
                ).unwrap_or_else(|_| {
                    assert!(false, "NAB_BUGSNAG_RS_API_KEY not found in environment, or contains invalid unicode");
                    "".to_string()
                }).as_str());
            cb.set_notifier(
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
                    ].to_vec()),
                }
            )
            .set_events(
                [
                    Event {
                        app: Some(App {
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

        #[cfg(feature = "optional-builders")]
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
        
            event_builder.set_exceptions([
                exception_builder.build().unwrap()
            ].to_vec());
            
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
