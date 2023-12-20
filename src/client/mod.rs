pub mod builder;
mod client;
pub use self::client::{
    ClientTraitAsync,
    ClientTraitSync,
    ClientTrait,
    ClientType
};
pub mod reqwest_session;
pub mod reqwest_error_async;
pub mod reqwest_error_sync;
//pub mod bs_client_builder;
