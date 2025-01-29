use serde::Serialize;

#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct App {
    #[serde(rename(serialize = "type"))]
    pub app_type: Option<String>,
    pub release_stage: Option<String>,
    pub version: Option<String>,
    pub version_code: Option<u16>,
    pub bundle_version: Option<String>,
    pub code_bundle_id: Option<String>
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl App {
    pub fn builder() -> AppBuilder {
        AppBuilder {
            app: App::default()
        }
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
pub struct AppBuilder {
    app: App
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl AppBuilder {
    pub fn set_app_type<'a>(&mut self, app_type: impl Into<Option<&'a str>>) -> &mut Self {
        self.app.app_type = app_type.into().map(|item| item.into());

        self
    }

    pub fn set_release_stage<'a>(&mut self, release_stage: impl Into<Option<&'a str>>) -> &mut Self {
        self.app.release_stage = release_stage.into().map(|item| item.into());

        self
    }
     
    pub fn set_version<'a>(&mut self, version: impl Into<Option<&'a str>>) -> &mut Self {
        self.app.version = version.into().map(|item| item.into());

        self
    }

     pub fn set_version_code(&mut self, version_code: impl Into<Option<u16>>) -> &mut Self {
        self.app.version_code = version_code.into();

        self
    }

     pub fn set_bundle_version<'a>(&mut self, bundle_version: impl Into<Option<&'a str>>) -> &mut Self {
        self.app.bundle_version = bundle_version.into().map(|item| item.into());

        self
    }

     pub fn set_code_bundle_id<'a>(&mut self, code_bundle_id: impl Into<Option<&'a str>>) -> &mut Self {
        self.app.code_bundle_id = code_bundle_id.into().map(|item| item.into());

        self
    }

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
            code_bundle_id: Some("1.0.3".into())
        };

        let app = App::builder()
            .set_app_type(reference_app.app_type.as_deref().unwrap())
            .set_release_stage(reference_app.release_stage.as_deref().unwrap())
            .set_version(reference_app.version.as_deref().unwrap())
            .set_version_code(reference_app.version_code.unwrap())
            .set_bundle_version(reference_app.bundle_version.as_deref().unwrap())
            .set_code_bundle_id(reference_app.code_bundle_id.as_deref().unwrap())
            .build();

        assert_eq!(reference_app, app)
    }
}