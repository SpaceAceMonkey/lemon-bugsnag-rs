use std::collections::HashMap;
use url::Url;
use crate::{error::Error};

use super::builder::{ErrorClientBuilderInternal, ClientBuilderInternal, BuilderOptions, SessionClientBuilderInternal};


/// Enum used to distinguish between BugSnag
/// client types.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClientType {
    Error,
    Session
}




/// Supertrait for synchronous and asynchronous client
/// traits.
/// 
// ToDo: Decide whether the send() function
// will consume the client, or allow the
// client to stick around to be re-used.
//
// ToDo: Think about threading. Should these or other
// of our structs be Sync? Should we be using Arcs
// to wrap clients or builders?
pub trait ClientTrait{}

/// Trait to be implemented for synchronous backend
/// clients. For example, a client built from
/// Reqwest::blocking.
#[cfg(feature = "sync")]
pub trait ClientTraitSync<T> : ClientTrait {
    fn send(&mut self) -> Result<T, Error>;
}

/// Trait to be implemented for asynchronous backend
/// clients. For example, a client based on the
/// async_impl components in Reqwest.
#[cfg(feature = "async")]
#[async_trait::async_trait]
pub trait ClientTraitAsync<T> : ClientTrait {
    async fn send(&mut self) -> Result<T, Error>;
}


