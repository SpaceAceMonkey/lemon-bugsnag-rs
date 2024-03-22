use std::process::id;

use serde::Serialize;

use super::enums::binary_arch::BinaryArch;

#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct App {
    pub id: Option<String>,
    pub version: Option<String>,
    pub version_code: Option<u16>,
    pub bundle_version: Option<String>,
    pub code_bundle_id: Option<String>,
    pub build_uuid: Option<String>,
    pub release_stage: Option<String>,
    #[serde(rename(serialize = "type"))]
    pub app_type: Option<String>,
    pub dsym_uuids: Option<Vec<String>>,
    pub duration: Option<i64>,
    pub duration_in_foreground: Option<i64>,
    pub in_foreground: Option<bool>,
    pub is_launching: Option<bool>,
    pub binary_arch: Option<BinaryArch>,
    pub running_on_rosetta: Option<bool>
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
    pub fn set_id<'a>(&mut self, id: impl Into<Option<&'a str>>) -> &mut Self {
        self.app.id = id.into().map(move |item| item.into());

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

     pub fn set_build_uuid<'a>(&mut self, build_uuid: impl Into<Option<&'a str>>) -> &mut Self {
        self.app.build_uuid = build_uuid.into().map(|item| item.into());

        self
    }

     pub fn set_release_stage<'a>(&mut self, release_stage: impl Into<Option<&'a str>>) -> &mut Self {
        self.app.release_stage = release_stage.into().map(|item| item.into());

        self
    }

     pub fn set_app_type<'a>(&mut self, app_type: impl Into<Option<&'a str>>) -> &mut Self {
        self.app.app_type = app_type.into().map(|item| item.into());

        self
    }

     pub fn set_dsym_uuids<'a>(&mut self, dsym_uuids: Option<Vec<&'a str>>) -> &mut Self {
        self.app.dsym_uuids = match dsym_uuids {
            Some(item) => {
                item
                    .into_iter()
                    .map(|value| value.to_string())
                    .collect::<Vec<String>>()
                    .into()
            },
            None => None,
        };

        self
    }

    pub fn set_duration(&mut self, duration: impl Into<Option<i64>>) -> &mut Self {
        self.app.duration = duration.into();

        self
    }

    pub fn set_duration_in_foreground(&mut self, duration_in_foreground: impl Into<Option<i64>>) -> &mut Self {
        self.app.duration_in_foreground = duration_in_foreground.into();

        self
    }

    pub fn set_in_foreground(&mut self, in_foreground: impl Into<Option<bool>>) -> &mut Self {
        self.app.in_foreground = in_foreground.into();

        self
    }

    pub fn set_is_launching(&mut self, is_launching: impl Into<Option<bool>>) -> &mut Self {
        self.app.is_launching = is_launching.into();

        self
    }

    pub fn set_binary_arch(&mut self, binary_arch: impl Into<Option<BinaryArch>>) -> &mut Self {
        self.app.binary_arch = binary_arch.into();

        self
    }

    pub fn set_running_on_rosetta(&mut self, running_on_rosetta: impl Into<Option<bool>>) -> &mut Self {
        self.app.running_on_rosetta = running_on_rosetta.into();

        self
    }

    pub fn build(&self) -> App {
        self.app.clone()
    }
}