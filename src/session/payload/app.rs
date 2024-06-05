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

#[cfg(feature = "builders-when-all-public")]
impl App {
    pub fn builder() -> AppBuilder {
        AppBuilder {
            app: App::default()
        }
    }
}

#[cfg(feature = "builders-when-all-public")]
pub struct AppBuilder {
    app: App
}

#[cfg(feature = "builders-when-all-public")]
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