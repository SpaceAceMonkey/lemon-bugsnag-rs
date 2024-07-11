use std::error::Error;

/// Trait to be implemented by builders specific to various backend providers,
/// such as Reqwest and Ureq. See client::reqwest_*_*. 

pub trait BackendBuilderTrait<T, E>
where
    E: Error
{
    fn build(self) -> Result<T, E>;
}
