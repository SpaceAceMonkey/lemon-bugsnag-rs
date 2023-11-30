use serde::Serialize;

use super::bs_enum_event_error_binary_arch::BsEnumEventErrorBinaryArch;

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BsEventErrorApp {
    pub id: Option<String>,
    pub version: Option<String>,
    // Android-only OS version number
    // ToDo: Bigger than u8?
    pub version_code: Option<u8>,
    pub bundle_version: Option<String>,
    pub code_bundle_id: Option<String>,
    pub build_uuid: Option<String>,
    pub release_stage: Option<String>,
    #[serde(rename(serialize = "type"))]
    pub bs_app_type: Option<String>,
    pub dsym_uuids: Option<Vec<String>>,
    // ToDo: Counts milliseconds. Use a smaller
    // number type?
    pub duration: Option<i64>,
    pub duration_in_foreground: Option<i64>,
    pub in_foreground: Option<bool>,
    pub is_launching: Option<bool>,
    pub binary_arch: Option<BsEnumEventErrorBinaryArch>,
    pub running_on_rosetta: Option<bool>
}