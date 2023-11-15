use serde::Serialize;

use crate::bs_common::bs_runtime_version::BsRuntimeVersion;


#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BsEventErrorDevice {
    pub hostname: Option<String>,
    pub id: Option<String>,
    pub manufacturere: Option<String>,
    pub mode: Option<String>,
    pub model_number: Option<String>,
    pub os_name: Option<String>,
    pub os_version: Option<String>,
    pub free_memory: Option<i64>,
    pub total_memory: Option<i64>,
    pub free_disk: Option<i64>,
    pub browser_name: Option<String>,
    pub browser_version: Option<String>,
    pub jailbroken: Option<bool>,
    pub orientation: Option<String>,
    // ToDo: Make this a datetime object of some sort?
    pub time: Option<String>,
    pub cpu_abi: Option<Vec<String>>,
    pub runtime_versions: Option<BsRuntimeVersion>,
    pub mac_catalyst_ios_version: Option<String>
}