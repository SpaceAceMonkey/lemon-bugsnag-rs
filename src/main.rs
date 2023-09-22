use std::collections::HashMap;

use bs_builder::{bs_client_builder::BsClientBuilder, bs_client_builder_trait::BsClientBuilderTrait};
use bs_client::{bs_error_client::BsErrorClient, bs_client_trait::BsClientTrait};
use reqwest::Url;

use crate::{bs_client::bs_client_type::BsClientType, bs_builder::bs_client_builder_options::BsClientBuilderOptions, bs_event::{bs_event_stack_trace_builder::BsEventStackTraceBuilder, bs_event_stack_trace_code::BsEventStackTraceCode}};

mod bs_client;
mod bs_builder;
mod bs_error;
mod bs_event;
mod bs_common;

pub fn main() {
    let client  =
        BsClientBuilder::error().reqwest().build().unwrap();

    // client.send();

    // let v: Vec<String> = [String::default()].into();
    // let e = bs_event::bs_enum_event_severity_reason_type::BsEnumEventSeverityReasonType::CallbackErrorIntercept;
    // println!("type: {}", e);

    // let z: &[Option<(usize, String)>] = &[Some((128, "This is some code".into()))];
    
    // let mut b = BsEventStackTraceBuilder::default();
    // b.set_line_number(64).set_file("This is a file")
    // .set_method("method").set_code(
    //     z
    // );

    // let mut q: HashMap<i64, &str> = HashMap::new();
    // q.insert(800, "This is line 800");
    // q.insert(802, "This is line 802");

    // let code: BsEventStackTraceCode = q.into();
    // println!("{:?}", code);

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
