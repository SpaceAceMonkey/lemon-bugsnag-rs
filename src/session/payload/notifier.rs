use serde::Serialize;

use crate::common::builder::error::BuilderError;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Notifier {
    pub name: String,
    pub version: String,
    pub url: Option<String>,
}

#[cfg(feature = "optional-builders")]
impl Notifier {
    pub fn builder() -> NotifierBuilder {
        NotifierBuilder::default()
    }
}

#[cfg(feature = "optional-builders")]
#[derive(Default)]
pub struct NotifierBuilder {
    notifier: Notifier,
    name: Option<String>,
    version: Option<String>
}

#[cfg(feature = "optional-builders")]
impl NotifierBuilder {
    pub fn set_name<'a>(&mut self, name: impl Into<Option<&'a str>>) -> &mut Self {
        self.name = name.into().map(|item| item.into());

        self
    }

    pub fn set_version<'a>(&mut self, version: impl Into<Option<&'a str>>) -> &mut Self {
        self.version = version.into().map(|item| item.into());

        self
    }

    pub fn set_url<'a>(&mut self, url: impl Into<Option<&'a str>>) -> &mut Self {
        self.notifier.url = url.into().map(|item| item.into());

        self
    }

    pub fn build(&mut self) -> Result<Notifier, BuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.name == None {
            missing_fields.push("name".to_string());
        }
        if self.version == None {
            missing_fields.push("version".to_string());
        }

        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField{
                context: "NotifierBuilder".to_string(),
                fields: missing_fields
            })
        } else {
            self.notifier.name = self.name.clone().unwrap();
            self.notifier.version = self.version.clone().unwrap();
            
            Ok(self.notifier.clone())
        }
    }
}