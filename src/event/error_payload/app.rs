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