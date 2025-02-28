/// Contains [crate::error::payload::notifier::Dependency]
/// and [crate::error::payload::notifier::DependencyBuilder],
/// which are used for building the error payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::notifier::dependency::{
///     Dependency,
///     DependencyBuilder
/// };
/// ```
pub mod dependency;
pub use dependency::{Dependency, DependencyBuilder};
/// Contains [crate::error::payload::notifier::Notifier] and 
/// [crate::error::payload::notifier::NotifierBuilder], which 
/// are used for building the error payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::notifier::notifier::{
///     Notifier,
///     NotifierBuilder
/// };
/// ```
pub mod notifier;
pub use notifier::{Notifier, NotifierBuilder};