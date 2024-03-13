use serde::Serialize;

use crate::error::BuilderError;

#[derive(Debug, Default, Clone, Serialize)]
pub struct NotifierDependencies {
    pub name: String,
    pub version: String,
    pub url: String
}

impl NotifierDependencies {
    pub fn builder() -> NotifierDependenciesBuilder {
        NotifierDependenciesBuilder::default()
    }
}

#[derive(Default)]
pub struct NotifierDependenciesBuilder {
    dependencies: NotifierDependencies,
    name: Option<String>,
    version: Option<String>,
    url: Option<String>
}

impl NotifierDependenciesBuilder {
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

    pub fn build(&mut self) -> Result<NotifierDependencies, BuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.name.is_none() {
            missing_fields.push("name".into());
        }
        if self.version.is_none() {
            missing_fields.push("version".into());
        }
        if self.url.is_none() {
            missing_fields.push("url".into());
        }

        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField("NotifierDependenciesBuilder", missing_fields))
        } else {
            self.dependencies.name = self.name.clone().unwrap();
            self.dependencies.version = self.version.clone().unwrap();
            self.dependencies.url = self.url.clone().unwrap();

            Ok(self.dependencies.clone())
        }
    }
}