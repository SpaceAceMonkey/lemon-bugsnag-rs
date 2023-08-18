use std::collections::HashMap;

use bs_client::{bs_error_client::BsErrorClient, bs_client_trait::BsClientTrait};
use reqwest::Url;

use crate::{bs_client::bs_client_type::BsClientType, bs_builder::bs_client_builder_options::BsClientBuilderOptions};

mod bs_client;
mod bs_builder;
mod bs_error;
mod bs_event;
mod bs_common;

pub fn main() {
    let e = bs_event::bs_enum_event_severity_reason_type::BsEnumEventSeverityReasonType::CallbackErrorIntercept;
    println!("type: {}", e);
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
