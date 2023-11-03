use crate::bs_error::bs_enum_builder_error::BsEnumBuilderError;

use super::{bs_notifier::BsNotifier, bs_notifier_dependencies::BsNotifierDependencies};

#[derive(Default)]
pub struct BsNotifierBuilder {
    notifier: BsNotifier,
    name: Option<String>,
    version: Option<String>,
    url: Option<String>
}

impl BsNotifierBuilder {
    pub fn set_name(&mut self, name: impl Into<String>) -> &mut Self {
        self.name = name.into().into();

        self
    }

    pub fn set_version(&mut self, version: impl Into<String>) -> &mut Self {
        self.version = version.into().into();

        self
    }

    pub fn set_url(&mut self, url: impl Into<String>) -> &mut Self {
        self.url = url.into().into();

        self
    }

    pub fn set_dependencies(
        &mut self,
        dependencies: Option<Vec<BsNotifierDependencies>>
    ) -> &mut Self {
        self.notifier.dependencies = dependencies;

        self
    }

    pub fn build(&mut self) -> Result<BsNotifier, BsEnumBuilderError> {
        // ToDo: See notes on BsNotifierDependenciesBuilder build() function.
        let mut missing_fields: Vec<String> = Vec::new();

        if self.name == None {
            missing_fields.push("name".into());
        }
        if self.version == None {
            missing_fields.push("version".into());
        }
        if self.url == None {
            missing_fields.push("url".into());
        }

        if missing_fields.len() > 0 {
            Err(BsEnumBuilderError::MissingField(missing_fields))
        } else {
            self.notifier.name = self.name.clone().unwrap();
            self.notifier.version = self.version.clone().unwrap();
            self.notifier.url = self.url.clone().unwrap();
            
            Ok(self.notifier.clone())
        }
    }
}