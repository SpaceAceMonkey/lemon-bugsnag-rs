use serde::Serialize;

#[cfg(feature = "optional-builders")]
use crate::common::builder::error::BuilderError;

/// Struct corresponding to the `session -> notifier` key in the BugSnag session
/// API payload.
///
/// ```
/// use lemon_bugsnag_rs::session::payload::notifier::Notifier;
///
/// let notifier = Notifier::default();
/// ```
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Notifier {
    /// Name of notifier sending session information
    pub name: String,
    /// Version of notifier sending session information
    pub version: String,
    /// Url of repository containing the notifier code
    pub url: Option<String>,
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl Notifier {
    /// Retrieve a [NotifierBuilder].
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::notifier::Notifier;
    ///
    /// let mut nb = Notifier::builder();
    /// ```
    pub fn builder() -> NotifierBuilder {
        NotifierBuilder::default()
    }
}

/// Builder used to generate an [Notifier] struct.
///
/// ```
/// use lemon_bugsnag_rs::session::payload::notifier::Notifier;
///
/// // Generally, you get the builder this way, rather than creating an
/// // AppBuilder struct manually.
/// let nb = Notifier::builder();
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
#[derive(Default)]
pub struct NotifierBuilder {
    notifier: Notifier,
    name: Option<String>,
    version: Option<String>,
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl NotifierBuilder {
    /// Set the name field of the Notifier struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::notifier::Notifier;
    ///
    /// let mut nb = Notifier::builder();
    ///
    /// // Give the name a value.
    /// nb.set_name("IOS Notifier");
    ///
    /// // Unset the name.
    /// nb.set_name(None);
    /// ```
    pub fn set_name<'a>(
        &mut self,
        name: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.name = name.into().map(|item| item.into());

        self
    }

    /// Set the version field of the Notifier struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::notifier::Notifier;
    ///
    /// let mut nb = Notifier::builder();
    ///
    /// // Give the version a value.
    /// nb.set_version("5.1.1");
    ///
    /// // Unset the version.
    /// nb.set_version(None);
    /// ```
    pub fn set_version<'a>(
        &mut self,
        version: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.version = version.into().map(|item| item.into());

        self
    }

    /// Set the url field of the Notifier struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::notifier::Notifier;
    ///
    /// let mut nb = Notifier::builder();
    ///
    /// // Give the url a value.
    /// nb.set_url("https://github.com/bugsnag/bugsnag-cocoa");
    ///
    /// // Unset the url.
    /// nb.set_url(None);
    /// ```
    pub fn set_url<'a>(
        &mut self,
        url: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.notifier.url = url.into().map(|item| item.into());

        self
    }

    /// Generate an [Notifier] struct using the options you set using the
    /// builder.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::notifier::Notifier;
    ///
    /// let mut nb = Notifier::builder();
    ///
    /// nb.set_name("IOS Notifier")
    ///     .set_version("0.1.3")
    ///     .set_url("https://github.com/bugsnag/bugsnag-cocoa");
    ///
    /// let notifier = nb.build();
    /// ```
    pub fn build(&mut self) -> Result<Notifier, BuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.name == None {
            missing_fields.push("name".to_string());
        }
        if self.version == None {
            missing_fields.push("version".to_string());
        }

        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField {
                context: "NotifierBuilder".to_string(),
                fields: missing_fields,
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
            url: Some(Url::parse("https://dev.null/").unwrap().to_string()),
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
