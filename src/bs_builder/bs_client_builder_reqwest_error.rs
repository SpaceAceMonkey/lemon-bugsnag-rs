use std::{rc::Rc, cell::RefCell, borrow::BorrowMut};

use reqwest::{ClientBuilder, header::{HeaderValue, HeaderMap, HeaderName}, Client};

use crate::{bs_client::{bs_client_trait::BsClientTrait, bs_client_reqwest_error::BsClientReqwestError}, bs_error::bs_error::BsError};

use super::{bs_backend_builder_trait::BsBackendBuilderTrait, bs_client_builder_options::BsClientBuilderOptions};

#[derive(Debug)]
pub struct BsClientBuilderReqwestError {
    pub client_or_builder: Rc<RefCell<ClientBuilder>>,
    pub options: BsClientBuilderOptions,
    pub cb: Rc<RefCell<ClientBuilder>>
}

impl BsClientBuilderReqwestError {
    ///
    /// ToDo: Not really necessary if we leave client_or_builder as a
    /// pub member of BsClientBuilderReqwestError.
    /// Do we want to make client_or_builder private?
    /// 
    pub fn set_client_or_builder(&mut self, client_or_builder: ClientBuilder) {
        self.client_or_builder = Rc::new(RefCell::new(client_or_builder));
    }

    pub fn blah(&mut self) -> Rc<RefCell<ClientBuilder>> {
        self.client_or_builder
    }
}

impl BsBackendBuilderTrait<BsClientReqwestError, Rc<RefCell<ClientBuilder>>> for BsClientBuilderReqwestError {
    fn client_or_builder(&self) -> Rc<RefCell<ClientBuilder>> {
        Rc::clone(&self.client_or_builder)
    }

    fn build(mut self) -> 
        Result<BsClientReqwestError, BsError> {
        let url = Self::cobble(&mut self.options);

        if self.options.api_key.is_some() {
            let headers = self.options.headers.as_mut().unwrap();
            headers.insert(
                "Bugsnag-Api-Key".to_string(),
                self.options.api_key.clone().unwrap()
            );
            
            // self.options.headers = Some(headers);
        }
todo!()
//         let client =
//             self.client_or_builder
//             // ToDo: I'm not sure I like relying on headers always being
//             // initialized. See comment in error() in
//             // bs_client_builder.rs for details. Perhaps we should not
//             // assume headers will always be initialized, and rather we
//             // should match on it before using it. See also api_key
//             // code, above.
//             .default_headers(self.options.headers.as_ref().unwrap().into_iter().map(
//                 |(header_name, header_value)| {
//                     (
//                         HeaderName::from_bytes(
//                             header_name.as_bytes()
//                         ).unwrap(),
//                         HeaderValue::from_str(&header_value).unwrap()
//                     )
//                 }
//             ).collect::<HeaderMap>())
//             .build()?;

//         let payload = crate::bs_event::bs_payload_error
//             ::BsPayloadError::default();
// // ToDo: Do we have to fall back to having reqwest_error() and reqwest_session()
// // in the backend builder rather than returning boxed variants? We can't force
// // the backends to support clone() or use non-consuming builders, so how do we
// // deal with having the client behind the &self reference?
//         Ok(BsClientReqwestError {
//             url,
//             client,
//             payload
//         })
    }
}
