/// Trait to be implemented by builders specific to various backend providers,
/// such as Reqwest and Ureq. See client::reqwest_*_*. 

// TODO: Do we need to constraint error here. Can it be StdError
// or can it be something else.
pub trait BackendBuilderTrait<T, E> {
    fn build(self) -> Result<T, E>;
}
