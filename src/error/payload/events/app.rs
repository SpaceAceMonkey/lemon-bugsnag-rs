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

#[cfg(feature = "optional-builders")]
impl App {
    pub fn builder() -> AppBuilder {
        AppBuilder {
            app: App::default()
        }
    }
}

#[cfg(feature = "optional-builders")]
pub struct AppBuilder {
    app: App
}

#[cfg(feature = "optional-builders")]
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

     pub fn set_dsym_uuids<'a>(&mut self, dsym_uuids: impl Into<Option<Vec<String>>>) -> &mut Self {
        self.app.dsym_uuids = dsym_uuids.into();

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

#[cfg(test)]
mod test {
    #[cfg(feature = "optional-builders")]
    #[test]
    pub fn test_error_payload_events_app_builder() {
        use crate::error::payload::events::app::App;
        use crate::error::payload::events::enums::binary_arch::BinaryArch;

        let test_app = App {
            id: "1".to_string().into(),
            version: "1.0".to_string().into(),
            version_code: 1.into(),
            bundle_version: "1.0".to_string().into(),
            code_bundle_id: "20".to_string().into(),
            build_uuid: "10".to_string().into(),
            release_stage: "15".to_string().into(),
            app_type: "rust".to_string().into(),
            dsym_uuids: ["acx".into(), "poi".into()].to_vec().into(),
            duration: 90000000.into(),
            duration_in_foreground: 800000.into(),
            in_foreground: true.into(),
            is_launching: true.into(),
            binary_arch: BinaryArch::Amd64.into(),
            running_on_rosetta: false.into(),
        };

        let mut app_builder = App::builder();
    
        let test_app_clone = test_app.clone();
        let app = app_builder
            .set_id(test_app_clone.id.as_deref())
            .set_version(test_app_clone.version.as_deref())
            .set_version_code(test_app_clone.version_code)
            .set_bundle_version(test_app_clone.bundle_version.as_deref())
            .set_code_bundle_id(test_app_clone.code_bundle_id.as_deref())
            .set_build_uuid(test_app_clone.build_uuid.as_deref())
            .set_release_stage(test_app_clone.release_stage.as_deref())
            .set_app_type(test_app_clone.app_type.as_deref())
            .set_dsym_uuids(test_app_clone.dsym_uuids)
            .set_duration(test_app_clone.duration)
            .set_duration_in_foreground(test_app_clone.duration_in_foreground)
            .set_in_foreground(test_app_clone.in_foreground)
            .set_is_launching(test_app_clone.is_launching)
            .set_binary_arch(test_app_clone.binary_arch)
            .set_running_on_rosetta(test_app_clone.running_on_rosetta)
            .build();

        assert_eq!(test_app, app);
    }
}