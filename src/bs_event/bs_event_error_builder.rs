use super::{bs_event_error_exception::BsEventErrorException, bs_event_error::BsEventError};

#[derive(Default)]
pub struct BsEventErrorBuilder {
    error_event: BsEventError
}

impl BsEventErrorBuilder {
    pub fn set_exceptions(exceptions: Vec<BsEventErrorException>) {

    }
}