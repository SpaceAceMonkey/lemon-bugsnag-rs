mod builder;
mod sync_decider;
mod traits;
mod cobbler;
mod builder_options;

pub use crate::client::builder::builder_options::BuilderOptions;
pub use sync_decider::SyncDeciderTrait;
pub use traits::backend_builder::BackendBuilderTrait;
pub use self::builder::{ClientBuilder, ErrorClientBuilderInternal};

#[cfg(feature = "reqwest")]
pub mod reqwest;
#[cfg(feature = "reqwest")]
pub use sync_decider::ReqwestErrorDecider;
#[cfg(feature = "ureq")]
pub mod ureq;