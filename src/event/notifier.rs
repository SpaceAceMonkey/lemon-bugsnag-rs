use serde::Serialize;

use crate::error::BuilderError;

use super::{notifier_dependencies::NotifierDependencies};

#[derive(Debug, Default, Clone, Serialize)]
pub struct Notifier {
    pub name: String,
    pub version: String,
    pub url: String,
    pub dependencies: Option<Vec<NotifierDependencies>>
}

impl Notifier {
    pub fn builder() -> NotifierBuilder {
        NotifierBuilder::default()
    }
}

#[derive(Default)]
pub struct NotifierBuilder {
    notifier: Notifier,
    name: Option<String>,
    version: Option<String>,
    url: Option<String>
}

impl NotifierBuilder {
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
        dependencies: Option<Vec<NotifierDependencies>>
    ) -> &mut Self {
        self.notifier.dependencies = dependencies;

        self
    }

    pub fn build(&mut self) -> Result<Notifier, BuilderError> {
        // ToDo: See notes on NotifierDependenciesBuilder build() function.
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
            Err(BuilderError::MissingField(missing_fields))
        } else {
            self.notifier.name = self.name.clone().unwrap();
            self.notifier.version = self.version.clone().unwrap();
            self.notifier.url = self.url.clone().unwrap();
            
            Ok(self.notifier.clone())
        }
    }
}