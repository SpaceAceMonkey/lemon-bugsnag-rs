use serde::Serialize;

#[cfg(feature = "optional-builders")]
use crate::common::builder::error::BuilderError;

/// Struct corresponding to the `notifier -> dependency` key in the BugSnag
/// error-reporting API payload. For platforms where multiple notifiers are used
/// to capture an event, an optional array containing the details of the
/// additional notifiers can be specified
///
/// ```
/// use lemon_bugsnag_rs::error::payload::notifier::Dependency;
///
/// let dependency = Dependency::default();
/// ```
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Dependency {
    /// Notifier name
    pub name: String,
    /// Current version of notifier
    pub version: String,
    /// url associated to notifier
    pub url: String,
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl Dependency {
    /// Retrieve a [DependencyBuilder].
    ///
    /// ```
    /// use lemon_bugsnag_rs::error::payload::notifier::Dependency;
    ///
    /// let db = Dependency::builder();
    /// ```
    pub fn builder() -> DependencyBuilder {
        DependencyBuilder::default()
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "convenience-intos")]
impl Into<Vec<Dependency>> for Dependency {
    fn into(self) -> Vec<Dependency> {
        [self].into()
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "convenience-intos")]
impl Into<Option<Vec<Dependency>>> for Dependency {
    fn into(self) -> Option<Vec<Dependency>> {
        Some([self].into())
    }
}

/// Builder used to generate a [Dependency] struct.
///
/// ```
/// use lemon_bugsnag_rs::error::payload::notifier::Dependency;
///
/// // Generally, you get the builder this way, rather than creating an
/// // DependencyBuilder struct manually.
/// let db = Dependency::builder();
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
#[derive(Default)]
pub struct DependencyBuilder {
    /// The dependency
    dependencies: Dependency,
    /// Notifier name
    name: Option<String>,
    /// Current version of notifier
    version: Option<String>,
    /// url associated to notifier
    url: Option<String>,
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl DependencyBuilder {
    /// Set the name field of the Dependency struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::error::payload::notifier::Dependency;
    ///
    /// let mut db = Dependency::builder();
    ///
    /// // Give the name a value.
    /// db.set_name("Notifier #1");
    ///
    /// // Unset the name.
    /// db.set_name(None);
    /// ```
    pub fn set_name<'a>(
        &mut self,
        name: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.name = name.into().map(|item| item.into());

        self
    }

    /// Set the version field of the Dependency struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::error::payload::notifier::Dependency;
    ///
    /// let mut db = Dependency::builder();
    ///
    /// // Give the version a value.
    /// db.set_version("Notifier #1");
    ///
    /// // Unset the version.
    /// db.set_version(None);
    /// ```
    pub fn set_version<'a>(
        &mut self,
        version: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.version = version.into().map(|item| item.into());

        self
    }

    /// Set the url field of the Dependency struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::error::payload::notifier::Dependency;
    ///
    /// let mut db = Dependency::builder();
    ///
    /// // Give the url a value.
    /// db.set_url("https://randomurl.gov");
    ///
    /// // Unset the url.
    /// db.set_url(None);
    /// ```
    pub fn set_url<'a>(
        &mut self,
        url: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.url = url.into().map(|item| item.into());

        self
    }

    /// Generate a [Dependency] struct using the options you set using the
    /// builder.
    ///
    /// ```
    /// use lemon_bugsnag_rs::error::payload::notifier::Dependency;
    ///
    /// let mut db = Dependency::builder();
    ///
    /// db.set_name("Thread #1")
    ///     .set_version("v1 alpha")
    ///     .set_url("https://randomurl.gov");
    ///
    /// let dependency = db.build().unwrap();
    /// ```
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
            Err(BuilderError::MissingField {
                context: "DependencyBuilder".to_string(),
                fields: missing_fields,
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
    use crate::error::payload::notifier::Dependency;

    #[test]
    pub fn test_dependency_builder() {
        let test_notifier_dependencies = [
            Dependency {
                name: "Dependency 1".to_string(),
                version: "Dependency 1 version".to_string(),
                url: "Dependency 1 url".to_string(),
            },
            Dependency {
                name: "Dependency 2".to_string(),
                version: "Dependency 2 Version".to_string(),
                url: "Dependency 2 Url".to_string(),
            },
        ]
        .to_vec();

        let notifier_dependencies = [
            Dependency::builder()
                .set_name(test_notifier_dependencies[0].name.as_str())
                .set_version(test_notifier_dependencies[0].version.as_str())
                .set_url(test_notifier_dependencies[0].url.as_str())
                .build()
                .unwrap(),
            Dependency::builder()
                .set_name(test_notifier_dependencies[1].name.as_str())
                .set_version(test_notifier_dependencies[1].version.as_str())
                .set_url(test_notifier_dependencies[1].url.as_str())
                .build()
                .unwrap(),
        ]
        .to_vec();

        assert_eq!(test_notifier_dependencies, notifier_dependencies);
    }
}
