use bs_client::{bs_error_client::BsErrorClient, bs_client_trait::BsClientTrait};

use crate::bs_client::bs_client_type::BsClientType;

mod bs_client;

pub fn main() {
    // let mut client: BsErrorClient = BsErrorClient {
    //     client_type: BsClientType::Error,
    //     host: "some host".into()
    // };
    // println!("{:?}", client);
    // client.set_host("another host")
    //     .set_host("A third host");
    // println!("{:?}", client);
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
