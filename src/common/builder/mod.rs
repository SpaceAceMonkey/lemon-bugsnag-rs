/// Common options and settings that will be used no matter which back end
/// networking library is chosen.
pub mod builder_options;
/// The base client builder underlying all other client builders. This struct
/// mainly deals with managing the options found in
/// [`builder_options::BuilderOptions`]. 
pub mod client_builder_internal;
pub mod error;