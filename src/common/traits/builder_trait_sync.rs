/// Trait to implement on client builders that provide both synchronous
/// and asynchronous clients. For a builder that provides only one or the
/// other, you can skip this trait and allow the user to call build() without
/// first calling blocking() or non_blocking().
/// 
/// See also [BuilderTraitAsync]
/// 
/// This trait provides the blocking() function, which should return a
/// synchronous client. See [Implementors](#implementors).
#[cfg(feature = "sync")]
pub trait BuilderTraitSync<S>
{
    /// Returns S where S is a synchronous client.
    /// See [ReqwestErrorDecider::blocking()](crate::error::reqwest::builder::decider::ReqwestErrorDecider::blocking()).
    fn blocking(self) -> S;
}
