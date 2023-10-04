use std::{collections::HashMap, rc::Rc, borrow::BorrowMut};

use bs_builder::{bs_client_builder::BsClientBuilder, bs_backend_builder_trait::BsBackendBuilderTrait};
use bs_client::{bs_error_client::BsErrorClient, bs_client_trait::BsClientTrait};
use reqwest::Url;
use rustls::client;

use crate::{bs_client::bs_client_type::BsClientType, bs_builder::bs_client_builder_options::BsClientBuilderOptions, bs_event::{bs_event_stack_trace_builder::BsEventStackTraceBuilder, bs_event_stack_trace_code::BsEventStackTraceCode}};

mod bs_client;
mod bs_builder;
mod bs_error;
mod bs_event;
mod bs_common;

pub fn main() {
    let client_builder = BsClientBuilder::error().reqwest();
    println!("{:?}", client_builder.client_or_builder);
    let cbm = client_builder.client_or_builder.borrow();
    cbm.http1_only();
    println!("{:?}", client_builder.client_or_builder);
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
