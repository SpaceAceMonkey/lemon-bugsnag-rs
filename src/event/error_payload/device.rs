use serde::Serialize;

use crate::event::runtime_version::RuntimeVersion;

#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub hostname: Option<String>,
    pub id: Option<String>,
    pub manufacturer: Option<String>,
    pub model: Option<String>,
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
    pub time: Option<String>,
    pub cpu_abi: Option<Vec<String>>,
    pub runtime_versions: Option<RuntimeVersion>,
    pub mac_catalyst_ios_version: Option<String>
}

#[cfg(feature = "builders-when-all-public")]
impl Device {
    pub fn builder() -> DeviceBuilder {
        DeviceBuilder {
            device: Device::default()
        }
    }
}

#[cfg(feature = "builders-when-all-public")]
pub struct DeviceBuilder {
    device: Device
}

#[cfg(feature = "builders-when-all-public")]
impl DeviceBuilder {
    pub fn set_hostname(
        &mut self,
        hostname: impl Into<Option<String>>
    ) -> &mut Self {
        self.device.hostname = hostname.into();

        self
    }

    pub fn set_id(
        &mut self,
        id: impl Into<Option<String>>
    ) -> &mut Self {
        self.device.id = id.into();

        self
    }

    pub fn set_manufacturer(
        &mut self,
        manufacturer: impl Into<Option<String>>
    ) -> &mut Self {
        self.device.manufacturer = manufacturer.into();

        self
    }

    pub fn set_model(
        &mut self,
        model: impl Into<Option<String>>
    ) -> &mut Self {
        self.device.model = model.into();

        self
    }

    pub fn set_model_number(
        &mut self,
        model_number: impl Into<Option<String>>
    ) -> &mut Self {
        self.device.model_number = model_number.into();

        self
    }

    pub fn set_os_name(
        &mut self,
        os_name: impl Into<Option<String>>
    ) -> &mut Self {
        self.device.os_name = os_name.into();

        self
    }

    pub fn set_os_version(
        &mut self,
        os_version: impl Into<Option<String>>
    ) -> &mut Self {
        self.device.os_version = os_version.into();

        self
    }

    pub fn set_free_memory(
        &mut self,
        free_memory: impl Into<Option<i64>>
    ) -> &mut Self {
        self.device.free_memory = free_memory.into();

        self
    }

    pub fn set_total_memory(
        &mut self,
        total_memory: impl Into<Option<i64>>
    ) -> &mut Self {
        self.device.total_memory = total_memory.into();

        self
    }

    pub fn set_free_disk(
        &mut self,
        free_disk: impl Into<Option<i64>>
    ) -> &mut Self {
         self.device.free_disk = free_disk.into();

        self
    }

    pub fn set_browser_name(
        &mut self,
        browser_name: impl Into<Option<String>>
    ) -> &mut Self {
        self.device.browser_name = browser_name.into();

        self
    }

    pub fn set_browser_version(
        &mut self,
        browser_version: impl Into<Option<String>>
    ) -> &mut Self {
        self.device.browser_version = browser_version.into();

        self
    }

    pub fn set_jailbroken(
        &mut self,
        jailbroken: impl Into<Option<bool>>
    ) -> &mut Self {
        self.device.jailbroken = jailbroken.into();

        self
    }

    pub fn set_orientation(
        &mut self,
        orientation: impl Into<Option<String>>
    ) -> &mut Self {
        self.device.orientation = orientation.into();

        self
    }

    pub fn set_time(
        &mut self,
        time: impl Into<Option<String>>
    ) -> &mut Self {
        self.device.time = time.into();

        self
    }

    pub fn set_cpu_abi(
        &mut self,
        cpu_abi: impl Into<Option<Vec<String>>>
    ) -> &mut Self {
        self.device.cpu_abi = cpu_abi.into();

        self
    }

    pub fn set_runtime_versions(
        &mut self,
        runtime_versions: impl Into<Option<RuntimeVersion>>
    ) -> &mut Self {
        self.device.runtime_versions = runtime_versions.into();

        self
    }

    pub fn set_mac_catalyst_ios_version(
        &mut self,
        mac_catalyst_ios_version: impl Into<Option<String>>
    ) -> &mut Self {
        self.device.mac_catalyst_ios_version
            = mac_catalyst_ios_version.into();

        self
    }

    pub fn build(&mut self) -> Device {
        self.device.clone()
    }
}