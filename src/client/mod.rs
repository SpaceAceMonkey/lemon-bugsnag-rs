pub mod builder;
mod client;
pub use self::client::{
    ClientTraitAsync,
    ClientTraitSync,
    ClientTrait,
    ClientType
};
// pub mod reqwest_session;
#[cfg(all(feature = "reqwest", feature = "async"))]
pub mod reqwest_error_async;
#[cfg(all(feature = "reqwest", feature = "sync"))]
pub mod reqwest_error_sync;
