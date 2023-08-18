use super::bs_notifier_dependencies::BsNotifierDependencies;

pub struct BsNotifier {
    pub name: String,
    pub version: String,
    pub url: String,
    pub dependencies: Option<Vec<BsNotifierDependencies>>
}