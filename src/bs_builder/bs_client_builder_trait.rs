use super::bs_backend_builder_trait::BsBackendBuilderTrait;

pub trait BsClientBuilderTrait {
    fn reqwest(self) -> Box<dyn BsBackendBuilderTrait>;
}
