mod client;
mod error;
mod event;

use event::{
    error_payload::exception::ExceptionBuilder, notifier::NotifierBuilder
};

pub fn main() {
    let mut notifier = NotifierBuilder::default();
    notifier
        .set_name("market-information-api-rust")
        .set_url("http://our.url")
        .set_version("1.0.0");
    let notifier = notifier.build().unwrap();

    let mut exception = ExceptionBuilder::default();
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;
    use futures::future::Either;
    use url::Url;
    use crate::{
        client::{builder::{ClientBuilder, ErrorClientBuilderInternal, SyncDeciderTrait, BackendBuilderTrait}, ClientTraitAsync, ClientTraitSync},
        event::{
            stack_trace::StackTrace, notifier::Notifier,
            notifier_dependencies::NotifierDependencies, error_payload::{enums::breadcrumb_type::BreadcrumbType, error::Event, app::App, exception::Exception, breadcrumb::Breadcrumb}, enums::runtime_type::RuntimeType, stack_trace_code::StackTraceCode,
        },
    };
    use super::*;

    fn get_error_client_builder() -> ErrorClientBuilderInternal {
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
                        [
                            Exception::builder()
                            .set_error_class("Exception name goes here")
                            .set_message("This is an error message")
                            .set_stack_trace(
                                [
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
                                ].into()
                            )
                            .set_runtime_type(RuntimeType::Go)
                            .build().unwrap()
                        ].into()
                    )
                    .set_breadcrumbs(
                        [
                            Breadcrumb::builder()
                                .set_timestamp("Right now")
                                .set_name("This is the name of a breadcrumb")
                                .set_breadcrumb_type(BreadcrumbType::Navigation)
                                .set_metadata(Some(HashMap::new()))
                                .build().unwrap()
                        ]
                    )
                    .set_meta_data(HashMap::from([("key".into(), "value".into())]))
                    .set_severity(event::event_severity::EventSeverity::Info)
                    .build().unwrap()
            ].to_vec()
        );

        cb
    }

    #[cfg(all(feature = "reqwest", feature = "sync"))]
    mod reqwest_sync {
        use crate::client::{ClientTraitSync, builder::{BackendBuilderTrait, SyncDeciderTrait}};
        use super::*;
        #[test]
        pub fn test_reqwest_sync() {
            let mut rq = get_error_client_builder().reqwest().blocking().build().unwrap();
            let result = rq.send();
    
            match result {
                Ok(_) => {
                    println!("Payload sent successfully.");
                }
                Err(error) => {
                    println!("Encountered error type {}", error);
                }
            }
        }

        #[test]
        pub fn test_configure() {
            let mut cb = ClientBuilder::error();
            cb.configure(
                "API_KEY",
                "Configure() test error",
                "This event was generated by test_configure()",
                event::event_severity::EventSeverity::Error,
                "NAB BugSnag Rust",
                "0.0.1",
                "https://github.com/SpaceAceMonkey/lemon-bugsnag-rs",
                Some("Rust library".into()),
                Some("development".into()),
                None);
    
            let result = cb.reqwest().blocking().build().unwrap().send();
    
            assert!(result.is_ok());
        }
    }

    #[cfg(all(feature = "reqwest", feature = "async"))]
    mod reqwest_async {
        use client::ClientTraitAsync;
        use crate::client::{builder::{BackendBuilderTrait, SyncDeciderTrait}, ClientTraitSync};

        use super::*;
        #[tokio::test]
        async fn test_request_async() {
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
                },
                None => ()
            }
    
            builder.events_mut().as_mut().unwrap().get_mut(0).unwrap().exceptions.get_mut(0)
                .unwrap().stack_trace.extend(StackTrace::grab());
    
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

        #[test]
        pub fn test_configure() {
            let mut cb = ClientBuilder::error();
            cb.configure(
                "API_KEY",
                "Configure() test error",
                "This event was generated by test_configure()",
                event::event_severity::EventSeverity::Error,
                "NAB BugSnag Rust",
                "0.0.1",
                "https://github.com/SpaceAceMonkey/lemon-bugsnag-rs",
                Some("Rust library".into()),
                Some("development".into()),
                None);
    
            let result = cb.reqwest().blocking().build().unwrap().send();
    
            assert!(result.is_ok());
        }
    }

    #[test]
    pub fn test_stacktrace_code_builder() {
        let mut builder = StackTraceCode::builder();
        builder.add(10, "PRINT HELLO")
        .add(20, "PRINT WORLD")
        .add(30, "GOTO 10");

        assert_eq!(builder.code().len(), 3);
        assert_eq!("PRINT HELLO", builder.get(10).unwrap());
        assert_eq!("PRINT WORLD", builder.get(20).unwrap());
        assert_eq!("GOTO 10", builder.get(30).unwrap());

        builder.add(30, "The end");
        assert_eq!(builder.code().len(), 3);
        assert_eq!("PRINT HELLO", builder.get(10).unwrap());
        assert_eq!("PRINT WORLD", builder.get(20).unwrap());
        assert_eq!("The end", builder.get(30).unwrap());
    }

    #[test]
    pub fn test_old_bugsnag() {
        let mut api = bugsnag::Bugsnag::new("API_KEY", env!("CARGO_MANIFEST_DIR"));
        api.set_app_info(Some(env!("CARGO_PKG_VERSION")),
                     Some("development"),
                     Some("rust"));
        api.notify("OLD_BUGSNAG", "This is another message from the rust bugsnag api.")
            .severity(bugsnag::Severity::Error);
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

        *builder.endpoint_mut() = from_some.clone().to_string().into();

        assert_eq!(builder.endpoint(), Some(from_some.clone().into()));

        // This is not intended to be an exhaustive test. We just want to show
        // that you can mutate pieces of the returned struct.
        assert_ne!(builder.events(), None);
        let exception_error_class = "test_mutable_getters() error class".to_string();
        let event_context = "test_mutable_getters() event context".to_string();
        let stack_trace_file = "test_mutable_getters() stack trace file".to_string();
        let stack_trace_line_number = 128;
        let stack_trace_method = "test_mutable_getters() stack trace method".to_string();
        let test_events: Vec<Event> = [Event::builder().set_exceptions(
            [Exception::builder()
            .set_error_class(exception_error_class)
            .set_stack_trace([
                StackTrace::builder()
                .set_file(stack_trace_file)
                .set_line_number(stack_trace_line_number)
                .set_method(stack_trace_method).build().unwrap()
            ].into())
            .build().unwrap()].into()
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

    #[test]
    pub fn test_drop() {
        let b = get_error_client_builder();
    }

    #[test]
    pub fn test_deref_wrapper() {
        let b = ClientBuilder::error();
        println!("B = {:?}", b);

        #[derive(Debug)]
        struct Blah {
            value: usize
        }
        
        impl Blah {
            pub fn blah(&self) -> &Self {
                // self.value = 256;
                
                self
            }
            
            pub fn new() -> Self {
                Self { value: 64 }
            }
        }
        let mut rcb = std::rc::Rc::new(Blah { value: 128 });
        println!("Rcb = {:?}", rcb);

    }

    #[tokio::test]
    pub async fn test_sync_async() {
        let mut b = get_error_client_builder();
        match b.events_mut() {
            Some(events) => {
                events.iter_mut().for_each(|event| {
                    event.exceptions.iter_mut().for_each(|exception| {
                        exception.error_class = "Sync/async: async.".into();
                    })
                });
            },
            None => ()
        }
        b.reqwest().non_blocking().build().unwrap().send().await;
    }

    #[test]
    pub fn test_sync_asyncb() {
         let mut b = get_error_client_builder();
        match b.events_mut() {
            Some(events) => {
                events.iter_mut().for_each(|event| {
                    event.exceptions.iter_mut().for_each(|exception| {
                        exception.error_class = "Sync/async: sync.".into();
                    })
                });
            },
            None => ()
        }

        b.reqwest().blocking().build().unwrap().send();
    }

    #[test]
    pub fn test_either() {
        #[derive(Debug)]
        pub struct Bleh{}

        #[derive(Debug)]
        pub struct Blah { t: Bleh }
        impl Blah {
            pub fn stuff() {
                println!("Stuff");
            }
        }
        impl std::ops::Deref for Blah {
            type Target = Bleh;

            fn deref(&self) -> &Self::Target {
                &self.t
            }
        }
        let e: Either<Blah, Blah> = tests::tests::Either::Left(Blah{t:Bleh{}});
let b = Blah{t:Bleh{}};
        println!("{:?}", e);
    }

    #[test]
    pub fn test_backtrace() {
        // println!("{:?}", backtrace::Backtrace::new());
        // backtrace::trace(|frame| {
        //     println!("{:x?}", frame.ip() as isize);
        //     backtrace::resolve(frame.ip(), |symbol| {
        //         symbol.addr().map(|a| {
        //             println!("{:x?}", a as isize)
        //         });
        //         // println!("{:x?}", symbol.addr().unwrap_or(ptr::null_mut()) as isize);
        //         // println!("{:x?}", ptr::null_mut::<*mut c_void>());
        //         // let addr = symbol.addr().unwrap();
        //         // let b = unsafe {
        //         //      CStr::from_ptr(addr as *const _)
        //         // };

        //         // // let d = addr as *const u32;
        //         // println!("{:?}", b);
        //         // let b: Option<u32> = None;
        //         // b.map(|z| {});
        //     });

        //     true
        // });

        // let s = StackTrace::grab();
        // println!("{:?}", s);
    }

  #[test]
  pub fn our_test() {
    struct I {
        value: Option<String>
    }
    impl I {
        pub fn i(&mut self) -> &mut Option<String> {
            &mut self.value
        }
    }
    let mut i = I { value: Some("I value".into()) };
    // let z = i.i() = Some("New value");
    // let s: String = "String".into();
    *i.i() = "New value".to_string().into();
    // z = &mut Some("Different string".into());
  }
}
