use serde::Serialize;

use super::runtime_version::RuntimeVersion;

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

#[cfg(feature = "optional-builders")]
impl Device {
    pub fn builder() -> DeviceBuilder {
        DeviceBuilder {
            device: Device::default()
        }
    }
}

#[cfg(feature = "optional-builders")]
pub struct DeviceBuilder {
    device: Device
}

#[cfg(feature = "optional-builders")]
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

    pub fn build(&self) -> Device {
        self.device.clone()
    }
}

#[cfg(test)]
mod test {
    #[cfg(feature = "optional-builders")]
    #[test]
    pub fn test_error_payload_events_device_builder() {
        use crate::error::payload::events::device::Device;
        use crate::error::payload::events::runtime_version::RuntimeVersion;

        let runtime_version = RuntimeVersion {
            android_api_level: "android_api_level".to_string().into(),
            bottle: "bottle".to_string().into(),
            celery: "Celery".to_string().into(),
            clang_version: "clang_version".to_string().into(),
            cocos2dx: "cocos2dx".to_string().into(),
            delayed_job: "delayed_job".to_string().into(),
            django: "django".to_string().into(),
            dotnet: "dotnet".to_string().into(),
            dotnet_api_compatibility: "dotnet_api_compatability"
                .to_string().into(),
            dotnet_clr: "dotnet_clr".to_string().into(),
            dotnet_scripting_runtime: "dotnet_scripting_runtime"
                .to_string().into(),
            electron: "electron".to_string().into(),
            event_machine: "event_machine".to_string().into(),
            expo_app: "expo_app".to_string().into(),
            expo_sdk: "expo_sdk".to_string().into(),
            flask: "flask".to_string().into(),
            gin: "gin".to_string().into(),
            go: "go".to_string().into(),
            java_type: "java_type".to_string().into(),
            java_version: "java_version".to_string().into(),
            jruby: "jruby".to_string().into(),
            laravel: "laravel".to_string().into(),
            lumen: "lumen".to_string().into(),
            magento: "magento".to_string().into(),
            mailman: "mailman".to_string().into(),
            martini: "martini".to_string().into(),
            negroni: "negroni".to_string().into(),
            node: "node".to_string().into(),
            os_build: "os_build".to_string().into(),
            php: "php".to_string().into(),
            python: "python".to_string().into(),
            que: "que".to_string().into(),
            rack: "rack".to_string().into(),
            rails: "rails".to_string().into(),
            rake: "rake".to_string().into(),
            react_native: "react_native".to_string().into(),
            react_native_js_engine: "react_native_js_engine"
                .to_string().into(),
            resque: "resque".to_string().into(),
            revel: "revel".to_string().into(),
            ruby: "ruby".to_string().into(),
            shoryoken: "shoryoken".to_string().into(),
            sidekiq: "sidekiq".to_string().into(),
            silex: "silex".to_string().into(),
            sinatra: "sinatra".to_string().into(),
            spring_boot: "spring_boot".to_string().into(),
            spring_framework: "spring_framework".to_string().into(),
            swift: "swift".to_string().into(),
            symfony: "symfony".to_string().into(),
            tornado: "tornado".to_string().into(),
            unity: "unity".to_string().into(),
            unity_scripting_backend: "unity_scripting_backend"
                .to_string().into(),
            wordpress: "wordpress".to_string().into(),
        };

        let test_device = Device {
            hostname: Some("hostname".into()),
            id: Some("id".into()),
            manufacturer: Some("manufacturer".into()),
            model: Some("model".into()),
            model_number: Some("mode number".into()),
            os_name: Some("os name".into()),
            os_version: Some("os version".into()),
            free_memory: Some(32768),
            total_memory: Some(65556),
            free_disk: Some(2000000000),
            browser_name: Some("Godzilla".into()),
            browser_version: Some("2.2 Tokyo".into()),
            jailbroken: Some(true),
            orientation: Some("Vertical".into()),
            time: Some("00:02:04UTC".into()),
            cpu_abi: Some(["What even is this?".into()].into()),
            runtime_versions: runtime_version.into(),
            mac_catalyst_ios_version: Some("ios version".into()),
        };
    
        let mut device_builder = Device::builder();
        let device = device_builder
            .set_hostname(test_device.hostname.clone())
            .set_id(test_device.id.clone())
            .set_manufacturer(test_device.manufacturer.clone())
            .set_model(test_device.model.clone())
            .set_model_number(test_device.model_number.clone())
            .set_os_name(test_device.os_name.clone())
            .set_os_version(test_device.os_version.clone())
            .set_free_memory(test_device.free_memory.clone())
            .set_total_memory(test_device.total_memory.clone())
            .set_free_disk(test_device.free_disk.clone())
            .set_browser_name(test_device.browser_name.clone())
            .set_browser_version(test_device.browser_version.clone())
            .set_jailbroken(test_device.jailbroken.clone())
            .set_orientation(test_device.orientation.clone())
            .set_time(test_device.time.clone())
            .set_cpu_abi(test_device.cpu_abi.clone())
            .set_runtime_versions(test_device.runtime_versions.clone())
            .set_mac_catalyst_ios_version(test_device.mac_catalyst_ios_version.clone())
            .build();

        assert_eq!(test_device, device);
    }
}