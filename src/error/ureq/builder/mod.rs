/// Provides [crate::error::ureq::builder::blocking::ClientBuilderUreqErrorSync],
/// which implements [BackendBuilderTraitSync](crate::common::traits::backend_builder_trait_sync::BackendBuilderTraitSync),
/// allowing the user to retrieve a blocking network client for use with the
/// BugSnag API.
///
/// ```
/// use lemon_bugsnag_rs::error::ureq::builder::blocking::ClientBuilderUreqErrorSync;
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "sync")))]
#[cfg(feature = "sync")]
pub mod blocking;
