use crate::error::error_client_builder_internal::ErrorClientBuilderInternal;

/// Trait to implement on clients whose networking library
/// supports both synchronous and asynchronous requests.
/// A = Asynchronous client builder
/// S = Synchronous client builder
/// This trait provides the blocking() and non_blocking()
/// interface for selecting which sort of networking
/// client to create and return to the caller.
pub trait SyncDeciderTrait<A, S>
{
    #[cfg(feature = "async")]
    fn non_blocking(self) -> A;
    #[cfg(feature = "sync")]
    fn blocking(self) -> S;
}

pub struct SyncDeciderInternal {
    pub(crate) builder: ErrorClientBuilderInternal
}