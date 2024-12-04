use serde::Serialize;

#[cfg(feature = "optional-builders")]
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

#[cfg(feature = "optional-builders")]
#[cfg(test)]
mod tests {
    use crate::error::payload::notifier::dependency::Dependency;

    #[test]
    pub fn test_dependency_builder() {
        let test_notifier_dependencies = [
            Dependency {
                name: "Dependency 1".to_string(),
                version: "Dependency 1 version".to_string(),
                url: "Dependency 1 url".to_string()
            },
            Dependency {
                name: "Dependency 2".to_string(),
                version: "Dependency 2 Version".to_string(),
                url: "Dependency 2 Url".to_string()
            },
        ].to_vec();

        let notifier_dependencies = [
            Dependency::builder()
                .set_name(test_notifier_dependencies[0].name.as_str())
                .set_version(test_notifier_dependencies[0].version.as_str())
                .set_url(test_notifier_dependencies[0].url.as_str())
                .build().unwrap(),
            Dependency::builder()
                .set_name(test_notifier_dependencies[1].name.as_str())
                .set_version(test_notifier_dependencies[1].version.as_str())
                .set_url(test_notifier_dependencies[1].url.as_str())
                .build().unwrap(),
        ].to_vec();

        assert_eq!(test_notifier_dependencies, notifier_dependencies);
    }
}