use serde::Serialize;

/// Struct corresponding to the `session -> app` key in the BugSnag session API
/// payload.
///
/// ```
/// use lemon_bugsnag_rs::session::payload::App;
///
/// let app = App::default();
/// ```
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct App {
    /// A specialized type for the application, such as the name of the worker
    /// queue, GUI toolkit, or web framework in use
    #[serde(rename(serialize = "type"))]
    pub app_type: Option<String>,
    /// The release stage where the error occurred. Ex) 'Beta', 'Production'
    pub release_stage: Option<String>,
    /// The apps current version
    pub version: Option<String>,
    /// The version code of the application (Android only)
    pub version_code: Option<u16>,
    /// The bundle version/build number of the application (iOS/macOS/tvOS only)
    pub bundle_version: Option<String>,
    /// A unique identifier to identify a code bundle release when using tools
    /// like CodePush (mobile only)
    pub code_bundle_id: Option<String>,
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl App {
    /// Retrieve an [AppBuilder].
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::App;
    ///
    /// let mut ab = App::builder();
    /// ```
    pub fn builder() -> AppBuilder {
        AppBuilder { app: App::default() }
    }
}

/// Builder used to generate an [App] struct.
///
/// ```
/// use lemon_bugsnag_rs::session::payload::App;
///
/// // Generally, you get the builder this way, rather than creating an
/// // AppBuilder struct manually.
/// let ab = App::builder();
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
pub struct AppBuilder {
    app: App,
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl AppBuilder {
    /// Set the app_type field of the App struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::App;
    ///
    /// let mut ab = App::builder();
    ///
    /// // Give the app_type a value.
    /// ab.set_app_type("rails");
    ///
    /// // Unset the app_type.
    /// ab.set_app_type(None);
    /// ```
    pub fn set_app_type<'a>(
        &mut self,
        app_type: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.app.app_type = app_type.into().map(|item| item.into());

        self
    }

    /// Set the release_stage field of the App struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::App;
    ///
    /// let mut ab = App::builder();
    ///
    /// // Give the release_stage a value.
    /// ab.set_release_stage("production");
    ///
    /// // Unset the release_stage.
    /// ab.set_release_stage(None);
    /// ```
    pub fn set_release_stage<'a>(
        &mut self,
        release_stage: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.app.release_stage = release_stage.into().map(|item| item.into());

        self
    }

    /// Set the version field of the App struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::App;
    ///
    /// let mut ab = App::builder();
    ///
    /// // Give the version a value.
    /// ab.set_version("0.1.3");
    ///
    /// // Unset the version.
    /// ab.set_version(None);
    /// ```
    pub fn set_version<'a>(
        &mut self,
        version: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.app.version = version.into().map(|item| item.into());

        self
    }

    /// Set the version_code field of the App struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::App;
    ///
    /// let mut ab = App::builder();
    ///
    /// // Give the version_code a value.
    /// ab.set_version_code(135);
    ///
    /// // Unset the version_code.
    /// ab.set_version_code(None);
    /// ```
    pub fn set_version_code(
        &mut self,
        version_code: impl Into<Option<u16>>,
    ) -> &mut Self {
        self.app.version_code = version_code.into();

        self
    }

    /// Set the bundle_version field of the App struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::App;
    ///
    /// let mut ab = App::builder();
    ///
    /// // Give the bundle_version a value.
    /// ab.set_bundle_version("246");
    ///
    /// // Unset the bundle_version.
    /// ab.set_bundle_version(None);
    /// ```
    pub fn set_bundle_version<'a>(
        &mut self,
        bundle_version: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.app.bundle_version = bundle_version.into().map(|item| item.into());

        self
    }

    /// Set the code_bundle_id field of the App struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::App;
    ///
    /// let mut ab = App::builder();
    ///
    /// // Give the code_bundle_id a value.
    /// ab.set_code_bundle_id("987");
    ///
    /// // Unset the code_bundle_id.
    /// ab.set_code_bundle_id(None);
    /// ```
    pub fn set_code_bundle_id<'a>(
        &mut self,
        code_bundle_id: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.app.code_bundle_id = code_bundle_id.into().map(|item| item.into());

        self
    }

    /// Generate an [App] struct using the options you set using the builder.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::App;
    ///
    /// let mut ab = App::builder();
    ///
    /// ab.set_app_type("rails")
    ///     .set_release_stage("production")
    ///     .set_version("0.1.3")
    ///     .set_version_code(135)
    ///     .set_bundle_version("246")
    ///     .set_code_bundle_id("987");
    ///
    /// let app = ab.build();
    /// ```
    pub fn build(&self) -> App {
        self.app.clone()
    }
}

#[cfg(feature = "optional-builders")]
#[cfg(test)]
mod test {
    use super::App;
    #[test]
    pub fn test_app_builder() {
        let reference_app = App {
            app_type: Some("Test App Type".into()),
            release_stage: Some("development".into()),
            version: Some("1.0.1".into()),
            version_code: Some(1),
            bundle_version: Some("1.0.2".into()),
            code_bundle_id: Some("1.0.3".into()),
        };

        let app = App::builder()
            .set_app_type(reference_app.app_type.as_deref().unwrap())
            .set_release_stage(reference_app.release_stage.as_deref().unwrap())
            .set_version(reference_app.version.as_deref().unwrap())
            .set_version_code(reference_app.version_code.unwrap())
            .set_bundle_version(
                reference_app.bundle_version.as_deref().unwrap(),
            )
            .set_code_bundle_id(
                reference_app.code_bundle_id.as_deref().unwrap(),
            )
            .build();

        assert_eq!(reference_app, app)
    }
}
