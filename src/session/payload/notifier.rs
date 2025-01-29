use serde::Serialize;

#[cfg(feature = "optional-builders")]
use crate::common::builder::error::BuilderError;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Notifier {
    pub name: String,
    pub version: String,
    pub url: Option<String>,
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl Notifier {
    pub fn builder() -> NotifierBuilder {
        NotifierBuilder::default()
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
#[derive(Default)]
pub struct NotifierBuilder {
    notifier: Notifier,
    name: Option<String>,
    version: Option<String>
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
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

#[cfg(feature = "optional-builders")]
#[cfg(test)]
mod test {
    use super::Notifier;
    use url::Url;

    #[test]
    pub fn test_notifier_builder() {
        let reference_notifier = Notifier {
            name: "Session Notifier Test".to_string(),
            version: "2.4.8".to_string(),
            url: Some(Url::parse("https://dev.null/").unwrap().to_string())
        };

        let reference_notifier_clone = reference_notifier.clone();

        let notifier = Notifier::builder()
            .set_name(reference_notifier_clone.name.as_str())
            .set_version(reference_notifier_clone.version.as_str())
            .set_url(reference_notifier_clone.url.unwrap().as_str())
            .build()
            .unwrap();

        assert_eq!(reference_notifier, notifier)
    }
}