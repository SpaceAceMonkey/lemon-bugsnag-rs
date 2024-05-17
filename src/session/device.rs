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
    pub jailbroken: Option<bool>,
    pub os_name: Option<String>,
    pub os_version: Option<String>,
    pub user_agent: Option<String>,
    pub runtime_versions: Option<RuntimeVersion>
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
    pub fn set_hostname<'a>(
        &mut self,
        hostname: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.hostname = hostname.into().map(|item| item.into());

        self
    }

    pub fn set_id<'a>(
        &mut self,
        id: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.id = id.into().map(|item| item.into());

        self
    }

    pub fn set_manufacturer<'a>(
        &mut self,
        manufacturer: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.manufacturer = manufacturer.into().map(|item| item.into());

        self
    }

    pub fn set_model<'a>(
        &mut self,
        model: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.model = model.into().map(|item| item.into());

        self
    }

    pub fn set_model_number<'a>(
        &mut self,
        model_number: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.model_number = model_number.into().map(|item| item.into());

        self
    }

    pub fn set_jailbroken(
      &mut self,
      jailbroken: impl Into<Option<bool>>
  ) -> &mut Self {
      self.device.jailbroken = jailbroken.into();

      self
  }

    pub fn set_os_name<'a>(
        &mut self,
        os_name: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.os_name = os_name.into().map(|item| item.into());

        self
    }

    pub fn set_os_version<'a>(
        &mut self,
        os_version: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.os_version = os_version.into().map(|item| item.into());

        self
    }

    pub fn set_user_agent<'a>(
      &mut self,
      user_agent: impl Into<Option<&'a str>>
  ) -> &mut Self {
      self.device.user_agent = user_agent.into().map(|item| item.into());

      self
  }

    pub fn set_runtime_versions(
      &mut self,
      runtime_versions: impl Into<Option<RuntimeVersion>>
  ) -> &mut Self {
      self.device.runtime_versions = runtime_versions.into();

      self
  }

    pub fn build(&self) -> Device {
        self.device.clone()
    }
}