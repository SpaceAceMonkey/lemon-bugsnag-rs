mod error;
mod session;
mod utility;


// For our dev testing, only. Crate a trait that only accepts Ts that are
// Send + Sync, then use it with our structs to make sure they are all
// being marked by the compiler as Send + Sync.
// #[cfg(test)]
// mod test {
//     use lemon_bugsnag_rs::{error::{error_client_builder_internal::ErrorClientBuilderInternal, reqwest::builder::{blocking::ClientBuilderReqwestErrorSync, non_blocking::ClientBuilderReqwestErrorAsync}, ureq::builder::blocking::ClientBuilderUreqErrorSync}, session::{reqwest::builder::{blocking::ClientBuilderReqwestSessionSync, non_blocking::ClientBuilderReqwestSessionAsync}, ureq::builder::blocking::ClientBuilderUreqSessionSync}};

//     trait IsSendSync<T> where T: Send + Sync {
//         fn is_send_sync(arg: T) -> () {
//             println!("Here we are");
//         }
//     }

//     pub struct Iss {}
//     impl IsSendSync<ErrorClientBuilderInternal> for Iss {}
//     impl IsSendSync<lemon_bugsnag_rs::error::payload::Notifier> for Iss {}
//     impl IsSendSync<lemon_bugsnag_rs::error::payload::Event> for Iss {}
//     impl IsSendSync<ClientBuilderReqwestErrorAsync> for Iss {}
//     impl IsSendSync<ClientBuilderReqwestErrorSync> for Iss {}
//     impl IsSendSync<lemon_bugsnag_rs::session::payload::notifier::Notifier> for Iss {}
//     impl IsSendSync<lemon_bugsnag_rs::session::payload::app::App> for Iss {}
//     impl IsSendSync<lemon_bugsnag_rs::session::payload::device::Device> for Iss {}
//     impl IsSendSync<lemon_bugsnag_rs::session::payload::sessions::Session> for Iss {}
//     impl IsSendSync<lemon_bugsnag_rs::session::payload::session_count::SessionCount> for Iss {}
//     impl IsSendSync<ClientBuilderReqwestSessionAsync> for Iss {}
//     impl IsSendSync<ClientBuilderReqwestSessionSync> for Iss {}
//     impl IsSendSync<ClientBuilderUreqErrorSync> for Iss {}
//     impl IsSendSync<ClientBuilderUreqSessionSync> for Iss {}
// }
