use serde::Serialize;

use super::{bs_notifier_dependencies::BsNotifierDependencies, bs_notifier_builder::BsNotifierBuilder};

#[derive(Default, Clone, Serialize)]
pub struct BsNotifier {
    pub name: String,
    pub version: String,
    pub url: String,
    pub dependencies: Option<Vec<BsNotifierDependencies>>
}

impl BsNotifier {
    pub fn builder() -> BsNotifierBuilder {
        BsNotifierBuilder::default()
    }
}