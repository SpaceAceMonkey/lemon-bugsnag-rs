use std::{collections::HashMap, rc::Rc, borrow::BorrowMut};

use bs_builder::{bs_client_builder::BsClientBuilder, bs_backend_builder_trait::BsBackendBuilderTrait};
use bs_client::{bs_error_client::BsErrorClient, bs_client_trait::BsClientTrait};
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
    let mut client_builder = BsClientBuilder::error().reqwest();
    // client_builder.
    let mut notifier = BsNotifierBuilder::default();
    notifier.set_name("market-information-api-rust").set_url("http://our.url").set_version("1.0.0");
    let notifier = notifier.build().unwrap();

    let mut exception = BsEventErrorExceptionBuilder::default();
    // exception.

}

// pub fn add(left: usize, right: usize) -> usize {
//     left + right
// }

// #[cfg(test)]
// mod tests {
//     use super::*;

//     #[test]
//     fn it_works() {
//         let result = add(2, 2);
//         assert_eq!(result, 4);
//     }
// }
