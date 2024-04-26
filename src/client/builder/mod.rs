mod builder;
mod sync_decider;
pub use builder::{BackendBuilderTrait, BuilderOptions, ClientBuilder, ClientBuilderInternal, ErrorClientBuilderInternal, SessionClientBuilderInternal};
pub use sync_decider::{SyncDeciderTrait};

#[cfg(feature = "reqwest")]
pub mod reqwest;
#[cfg(feature = "reqwest")]
pub use sync_decider::{ReqwestErrorDecider};
#[cfg(feature = "ureq")]
pub mod ureq;