use serde::Serialize;

use crate::error::BuilderError;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct NotifierDependency {
    pub name: String,
    pub version: String,
    pub url: String
}

impl NotifierDependency {
    pub fn builder() -> NotifierDependencyBuilder {
        NotifierDependencyBuilder::default()
    }
}

#[derive(Default)]
pub struct NotifierDependencyBuilder {
    dependencies: NotifierDependency,
    name: Option<String>,
    version: Option<String>,
    url: Option<String>
}

impl NotifierDependencyBuilder {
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

    pub fn build(&mut self) -> Result<NotifierDependency, BuilderError> {
        let mut missing_fields: Vec<&str> = Vec::new();

        if self.name.is_none() {
            missing_fields.push("name");
        }
        if self.version.is_none() {
            missing_fields.push("version");
        }
        if self.url.is_none() {
            missing_fields.push("url");
        }

        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField("NotifierDependencyBuilder", missing_fields))
        } else {
            self.dependencies.name = self.name.clone().unwrap();
            self.dependencies.version = self.version.clone().unwrap();
            self.dependencies.url = self.url.clone().unwrap();

            Ok(self.dependencies.clone())
        }
    }
}