// use crate::bs_error::bs_error::BsError;

use crate::bs_error::bs_error::BsError;

// ToDo: Decide whether the send() function
// will consume the client, or allow the
// client to stick around to be re-used.
pub trait BsClientTrait<T> {
    fn send(&mut self) -> Result<T, BsError>;
 }

