use crate::bs_error::bs_builder_error::BsBuilderError;

use super::{bs_notifier::BsNotifier, bs_notifier_dependencies::BsNotifierDependencies};

#[derive(Default)]
pub struct BsNotifierBuilder {
    notifier: BsNotifier
}

impl BsNotifierBuilder {
    pub fn set_name(&mut self, name: impl Into<String>) -> &mut Self {
        self.notifier.name = name.into();

        self
    }

    pub fn set_version(&mut self, version: impl Into<String>) -> &mut Self {
        self.notifier.version = version.into();

        self
    }

    pub fn set_url(&mut self, url: impl Into<String>) -> &mut Self {
        self.notifier.url = url.into();

        self
    }

    pub fn set_dependencies(
        &mut self,
        dependencies: Option<Vec<BsNotifierDependencies>>
    ) -> &mut Self {
        self.notifier.dependencies = dependencies;

        self
    }

    pub fn build(self) -> Result<BsNotifier, BsBuilderError> {
        // ToDo: See notes on BsNotifierDependenciesBuilder build() function.
        let mut missing_fields: Vec<String> = Vec::new();

        let empty_string: String = "".into();
        if self.notifier.name == empty_string {
            missing_fields.push("name".into());
        }
        if self.notifier.version == empty_string {
            missing_fields.push("version".into());
        }
        if self.notifier.url == empty_string {
            missing_fields.push("url".into());
        }

        if missing_fields.len() > 0 {
            Err(BsBuilderError::MissingField(missing_fields))
        } else {
            Ok(self.notifier)
        }
    }
}