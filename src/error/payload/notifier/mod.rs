/// Contains [crate::error::payload::notifier::dependency::Dependency]
/// and [crate::error::payload::notifier::dependency::DependencyBuilder],
/// which are used for building the error payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::notifier::dependency::{
///     Dependency,
///     DependencyBuilder
/// };
/// ```
pub mod dependency;
/// Contains [crate::error::payload::notifier::notifier::Notifier] and 
/// [crate::error::payload::notifier::notifier::NotifierBuilder], which 
/// are used for building the error payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::notifier::notifier::{
///     Notifier,
///     NotifierBuilder
/// };
/// ```
pub mod notifier;