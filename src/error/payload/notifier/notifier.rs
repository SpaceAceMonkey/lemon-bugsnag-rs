use serde::Serialize;

#[cfg(feature = "optional-builders")]
use crate::common::builder::error::BuilderError;

use super::dependency::Dependency;

/// Struct corresponding to the `notifier` key in the BugSnag 
/// error-reporting API payload. Contains properties used within
/// bugsnag to track the error
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::notifier::notifier::Notifier;
/// 
/// let notifier = Notifier::default();
/// ```
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Notifier {
    /// the name of notifier
    pub name: String,
    /// the current version of the notifier
    pub version: String,
    /// the url of the notifier
    pub url: String,
    /// For platforms where multiple notifiers are capture an event, an optional
    /// array containing details of additional notifiers can be specified
    pub dependencies: Option<Vec<Dependency>>
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl Notifier {
    /// Retrieve a [NotifierBuilder].
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::notifier::notifier::Notifier;
    /// 
    /// let dnb = Notifier::builder();
    /// ```
    pub fn builder() -> NotifierBuilder {
        NotifierBuilder::default()
    }
}

/// Builder used to generate a [Notifier] struct.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::notifier::notifier::Notifier;
/// 
/// // Generally, you get the builder this way, rather than creating an
/// // DependencyBuilder struct manually.
/// let nb = Notifier::builder();
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
#[derive(Default)]
pub struct NotifierBuilder {
    notifier: Notifier,
    /// the name of notifier
    name: Option<String>,
    /// the current version of the notifier
    version: Option<String>,
    /// the url of the notifier
    url: Option<String>    
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl NotifierBuilder {
    /// Set the name field of the Notifier struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::notifier::notifier::Notifier;
    /// 
    /// let mut nb = Notifier::builder();
    /// 
    /// // Give the name a value.
    /// nb.set_name("Notifier #1");
    /// 
    /// // Unset the name.
    /// nb.set_name(None);
    /// ```
    pub fn set_name<'a>(&mut self, name: impl Into<Option<&'a str>>) -> &mut Self {
        self.name = name.into().map(|item| item.into());

        self
    }

    /// Set the version field of the Notifier struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::notifier::notifier::Notifier;
    /// 
    /// let mut nb = Notifier::builder();
    /// 
    /// // Give the version a value.
    /// nb.set_version("1.3.4");
    /// 
    /// // Unset the version.
    /// nb.set_version(None);
    /// ```
    pub fn set_version<'a>(&mut self, version: impl Into<Option<&'a str>>) -> &mut Self {
        self.version = version.into().map(|s| s.into());

        self
    }

    /// Set the url field of the Notifier struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::notifier::notifier::Notifier;
    /// 
    /// let mut nb = Notifier::builder();
    /// 
    /// // Give the url a value.
    /// nb.set_url("https://randomurl.gov");
    /// 
    /// // Unset the url.
    /// nb.set_url(None);
    /// ```
    pub fn set_url<'a>(&mut self, url: impl Into<Option<&'a str>>) -> &mut Self {
        self.url = url.into().map(|item| item.into());

        self
    }

    /// Set the dependencies field of the Notifier struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::notifier::{
    ///     notifier::Notifier,
    ///     dependency::Dependency
    /// };
    /// 
    /// let mut nb = Notifier::builder();
    /// let dependency = Dependency::default();
    /// 
    /// // Give the dependency a value.
    /// nb.set_dependencies(dependency);
    /// 
    /// // Unset the dependency.
    /// nb.set_dependencies(None);
    /// ```
    pub fn set_dependencies(
        &mut self,
        dependencies: impl Into<Option<Vec<Dependency>>>
    ) -> &mut Self {
        self.notifier.dependencies = dependencies.into();

        self
    }

    /// Generate a [Notifier] struct using the options you set using the 
    /// builder.
    /// 
    /// ```
        /// use lemon_bugsnag_rs::error::payload::notifier::{
    ///     notifier::Notifier,
    ///     dependency::Dependency
    /// };
    /// 
    /// let mut nb = Notifier::builder();
    /// let dependency = Dependency::default();
    ///
    /// nb.set_name("Thread #1")
    ///     .set_version("v1 alpha")
    ///     .set_url("https://randomurl.gov")
    ///     .set_dependencies(dependency);
    /// 
    /// let notifier = nb.build().unwrap();
    /// ```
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
    #[cfg(feature = "optional-builders")]
    mod error_notifier {
        use crate::error::payload::{notifier::dependency::Dependency, Notifier};
    
        use crate::test::test_error_utility::get_error_client_builder;
    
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
    
            let test_notifier = Notifier {
                name: "Name".into(),
                version: "Version".into(),
                url: "Url".into(),
                dependencies: test_notifier_dependencies.into(),
            };
    
            let test_notifier_clone = test_notifier.clone();
    
            let notifier = Notifier::builder()
                .set_name(test_notifier_clone.name.as_ref())
                .set_version(test_notifier_clone.version.as_ref())
                .set_url(test_notifier_clone.url.as_ref())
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