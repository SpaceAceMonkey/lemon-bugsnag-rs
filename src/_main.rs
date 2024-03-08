mod client;
mod error;
mod event;


pub fn main() {
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, str::FromStr};
    use futures::future::Either;
    use url::Url;
    use crate::{
        client::{builder::{ClientBuilder, ErrorClientBuilderInternal, SyncDeciderTrait, BackendBuilderTrait}, ClientTraitAsync, ClientTraitSync},
        event::{
            stack_trace::StackTrace, notifier::Notifier,
            notifier_dependencies::NotifierDependencies, error_payload::{enums::breadcrumb_type::BreadcrumbType, error::Event, app::App, exception::Exception, breadcrumb::Breadcrumb}, enums::runtime_type::RuntimeType, stack_trace_code::StackTraceCode,
        },
    };
    use self::client::builder::reqwest::error_async::ClientBuilderReqwestErrorAsync;

    use super::*;


    #[test]
    pub fn test_old_bugsnag() {
        let mut api = bugsnag::Bugsnag::new("API_KEY", env!("CARGO_MANIFEST_DIR"));
        api.set_app_info(Some(env!("CARGO_PKG_VERSION")),
                     Some("development"),
                     Some("rust"));
        api.notify("OLD_BUGSNAG", "This is another message from the rust bugsnag api.")
            .severity(bugsnag::Severity::Error);
    }

    #[cfg(feature = "drop")]
    mod test_drop {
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
        
        match b.reqwest().non_blocking().build().unwrap().send().await {
            Ok(_) => (),
            Err(_) => assert!(false, "Error sending async request."),
        }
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

        match b.reqwest().blocking().build().unwrap().send() {
            Ok(_) => (),
            Err(_) => assert!(false, "Error sending synchronous request."),
        }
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
}
