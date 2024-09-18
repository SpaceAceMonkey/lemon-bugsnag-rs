use serde::Serialize;

use crate::common::builder::error::BuilderError;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Dependency {
    pub name: String,
    pub version: String,
    pub url: String
}

#[cfg(feature = "optional-builders")]
impl Dependency {
    pub fn builder() -> DependencyBuilder {
        DependencyBuilder::default()
    }
}

#[cfg(feature = "optional-builders")]
#[derive(Default)]
pub struct DependencyBuilder {
    dependencies: Dependency,
    name: Option<String>,
    version: Option<String>,
    url: Option<String>
}

#[cfg(feature = "optional-builders")]
impl DependencyBuilder {
    pub fn set_name<'a>(&mut self, name: impl Into<Option<&'a str>>) -> &mut Self {
        self.name = name.into().map(|item| item.into());

        self
    }

    pub fn set_version<'a>(&mut self, version: impl Into<Option<&'a str>>) -> &mut Self {
        self.version = version.into().map(|item| item.into());

        self
    }

    pub fn set_url<'a>(&mut self, url: impl Into<Option<&'a str>>) -> &mut Self {
        self.url = url.into().map(|item| item.into());
        
        self
    }

    pub fn build(&mut self) -> Result<Dependency, BuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.name.is_none() {
            missing_fields.push("name".to_string());
        }
        if self.version.is_none() {
            missing_fields.push("version".to_string());
        }
        if self.url.is_none() {
            missing_fields.push("url".to_string());
        }

        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField{
                context: "DependencyBuilder".to_string(),
                fields: missing_fields
            })
        } else {
            self.dependencies.name = self.name.clone().unwrap();
            self.dependencies.version = self.version.clone().unwrap();
            self.dependencies.url = self.url.clone().unwrap();

            Ok(self.dependencies.clone())
        }
    }
}