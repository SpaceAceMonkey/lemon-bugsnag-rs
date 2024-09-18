use serde::Serialize;

use crate::common::builder::error::BuilderError;

use super::dependency::Dependency;

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Notifier {
    pub name: String,
    pub version: String,
    pub url: String,
    pub dependencies: Option<Vec<Dependency>>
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
    version: Option<String>,
    url: Option<String>
}

#[cfg(feature = "optional-builders")]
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
        dependencies: Option<Vec<Dependency>>
    ) -> &mut Self {
        self.notifier.dependencies = dependencies;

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
        if self.url == None {
            missing_fields.push("url".to_string());
        }

        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField{
                context: "NotifierBuilder".to_string(),
                fields: missing_fields
            })
        } else {
            self.notifier.name = self.name.clone().unwrap();
            self.notifier.version = self.version.clone().unwrap();
            self.notifier.url = self.url.clone().unwrap();
            
            Ok(self.notifier.clone())
        }
    }
}




#[cfg(test)]
mod tests {
    mod error_notifier {
        use crate::error::payload::{notifier::dependency::Dependency, Notifier};
    
        use crate::test::test_utility::get_error_client_builder;
    
        #[test]
        pub fn notifier() {
            let mut client_builder = get_error_client_builder();
    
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
    
            let test_notifier = Notifier {
                name: "Name".to_string(),
                version: "Version".to_string(),
                url: "Url".to_string(),
                dependencies: test_notifier_dependencies.into(),
            };
    
            let test_notifier_clone = test_notifier.clone();
    
            let notifier = Notifier::builder()
                .set_name(test_notifier_clone.name)
                .set_version(test_notifier_clone.version)
                .set_url(test_notifier_clone.url)
                .set_dependencies(test_notifier_clone.dependencies)
                .build().unwrap();
    
            assert_eq!(test_notifier, notifier);
    
            client_builder.set_notifier(notifier);
    
            assert_eq!(&test_notifier, client_builder.notifier().unwrap());
    
            client_builder.set_notifier(None);
    
            assert!(client_builder.notifier().is_none());
        }
    }
}