use serde::Serialize;

use super::bs_notifier_dependencies_builder::BsNotifierDependenciesBuilder;

#[derive(Default, Clone, Serialize)]
pub struct BsNotifierDependencies {
    pub name: String,
    pub version: String,
    pub url: String
}

impl BsNotifierDependencies {
    pub fn builder() -> BsNotifierDependenciesBuilder {
        BsNotifierDependenciesBuilder::default()
    }
}