// use crate::bs_error::bs_error::BsError;

use crate::bs_error::bs_error::BsError;

// ToDo: Decide whether the send() function
// will consume the client, or allow the
// client to stick around to be re-used.
//
// ToDo: Think about threading. Should these or other
// of our structs be Sync? Should we be using Arcs
// to wrap clients or builders?
pub trait BsClientTrait{}

pub trait BsClientTraitSync<T> : BsClientTrait {
    fn send(&mut self) -> Result<T, BsError>;
}

#[async_trait::async_trait]
pub trait BsClientTraitAsync<T> : BsClientTrait {
    async fn send(&mut self) -> Result<T, BsError>;
}