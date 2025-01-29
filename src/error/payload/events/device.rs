use serde::Serialize;

use super::runtime_version::RuntimeVersion;

/// Defines the struture of the device key in the error payload.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::device::Device;
/// 
/// let device = Device::default();
/// ```
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// The hostname of the server, if any, where your application is running.
    pub hostname: Option<String>,
    /// A unique identifier for the device.
    pub id: Option<String>,
    /// The manufacturer of the device.
    pub manufacturer: Option<String>,
    /// The model of the device.
    pub model: Option<String>,
    /// The model number of the device.
    pub model_number: Option<String>,
    /// The device's operating system.
    pub os_name: Option<String>,
    /// The version of the device's operating system.
    pub os_version: Option<String>,
    /// The amount of unused RAM on the device, specified in bytes.
    pub free_memory: Option<i64>,
    /// The total RAN available on the device, specified in bytes.
    pub total_memory: Option<i64>,
    /// The amount of unused space on the device's storage system,
    /// specifid in bytes.
    pub free_disk: Option<i64>,
    /// The name of the browser being used. Applies only to web applications.
    pub browser_name: Option<String>,
    /// The version of the browser being used. Applies only to web applications.
    pub browser_version: Option<String>,
    /// Is the device jailbroken?
    pub jailbroken: Option<bool>,
    /// The orientation of the device at the time of the error.
    pub orientation: Option<String>,
    /// The ISO 8601 timestamp at which the error occurred.
    pub time: Option<String>,
    /// An array of ABIs supported by the device. Android only.
    pub cpu_abi: Option<Vec<String>>,
    /// The versions of relevant runtimes, languages, and frameworks in use
    /// on the device. Appropriate values vary by platform.
    pub runtime_versions: Option<RuntimeVersion>,
    /// The device's Mac catalyst iOS version.
    pub mac_catalyst_ios_version: Option<String>
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl Device {
    /// Returns a builder used to create [Device]s.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// // ... configure builder.
    /// 
    /// let device = builder.build();
    /// ```
    pub fn builder() -> DeviceBuilder {
        DeviceBuilder {
            device: Device::default()
        }
    }
}

/// Builder used to generate [Device] structs.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::device::Device;
/// 
/// let mut db = Device::builder();
/// let device = db.set_hostname("mysite.dev")
///     .set_model("Claudia Schiffer")
///     // Configure other fields as desired.
///     .build();
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
pub struct DeviceBuilder {
    /// The [Device] struct being built by this builder.
    device: Device
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl DeviceBuilder {
    /// Set the [hostname](Device::hostname) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_hostname("mydev.site");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("mydev.site", device.hostname.unwrap());
    /// ```
    pub fn set_hostname<'a>(
        &mut self,
        hostname: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.hostname = hostname.into().map(|hostname| hostname.into());

        self
    }

    /// Set the [id](Device::id) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_id("5054P8292AINQKVMIGSQGUVLFVDNVRNQYFILAPVC");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("5054P8292AINQKVMIGSQGUVLFVDNVRNQYFILAPVC", device.id.unwrap());
    /// ```
    pub fn set_id<'a>(
        &mut self,
        id: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.id = id.into().map(|id| id.into());

        self
    }

    /// Set the [manufacturer](Device::manufacturer) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_manufacturer("Big Tech, INC.");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("Big Tech, INC.", device.manufacturer.unwrap());
    /// ```
    pub fn set_manufacturer<'a>(
        &mut self,
        manufacturer: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.manufacturer = manufacturer.into().map(
            |manufacturer| manufacturer.into()
        );

        self
    }

    /// Set the [model](Device::model) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_model("Finger Poker 2000");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("Finger Poker 2000", device.model.unwrap());
    /// ```
    pub fn set_model<'a>(
        &mut self,
        model: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.model = model.into().map(|model| model.into());

        self
    }

    /// Set the [model_number](Device::model_number) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_model_number("222b");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("222b", device.model_number.unwrap());
    /// ```
    pub fn set_model_number<'a>(
        &mut self,
        model_number: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.model_number = model_number.into().map(
            |model_number| model_number.into()
        );

        self
    }

    /// Set the [os_name](Device::os_name) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_os_name("Linux.");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("Linux.", device.os_name.unwrap());
    /// ```
    pub fn set_os_name<'a>(
        &mut self,
        os_name: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.os_name = os_name.into().map(|os_name| os_name.into());

        self
    }

    /// Set the [os_version](Device::os_version) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_os_version("2024-12-01");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("2024-12-01", device.os_version.unwrap());
    /// ```
    pub fn set_os_version<'a>(
        &mut self,
        os_version: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.os_version = os_version.into().map(
            |os_version| os_version.into()
        );

        self
    }

    /// Set the [free_memory](Device::free_memory) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_free_memory(4294967296);
    /// 
    /// # let device = builder.build();
    /// # assert_eq!(4294967296, device.free_memory.unwrap());
    /// ```
    pub fn set_free_memory(
        &mut self,
        free_memory: impl Into<Option<i64>>
    ) -> &mut Self {
        self.device.free_memory = free_memory.into();

        self
    }

    /// Set the [total_memory](Device::total_memory) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_total_memory(34359738368);
    /// 
    /// # let device = builder.build();
    /// # assert_eq!(34359738368, device.total_memory.unwrap());
    /// ```
    pub fn set_total_memory(
        &mut self,
        total_memory: impl Into<Option<i64>>
    ) -> &mut Self {
        self.device.total_memory = total_memory.into();

        self
    }

    /// Set the [free_disk](Device::free_disk) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_free_disk(17179869184);
    /// 
    /// # let device = builder.build();
    /// # assert_eq!(17179869184, device.free_disk.unwrap());
    /// ```
    pub fn set_free_disk(
        &mut self,
        free_disk: impl Into<Option<i64>>
    ) -> &mut Self {
         self.device.free_disk = free_disk.into();

        self
    }

    /// Set the [browser_name](Device::browser_name) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_browser_name("Brave Browser");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("Brave Browser", device.browser_name.unwrap());
    /// ```
    pub fn set_browser_name<'a>(
        &mut self,
        browser_name: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.browser_name = browser_name.into().map(
            |browser_name| browser_name.into()
        );

        self
    }

    /// Set the [browser_version](Device::browser_version) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_browser_version("1.74.100");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("1.74.100", device.browser_version.unwrap());
    /// ```
    pub fn set_browser_version<'a>(
        &mut self,
        browser_version: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.browser_version = browser_version.into().map(
            |browser_version| browser_version.into()
        );

        self
    }

    /// Set the [jailbroken](Device::jailbroken) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_jailbroken(true);
    /// 
    /// # let device = builder.build();
    /// # assert_eq!(true, device.jailbroken.unwrap());
    /// ```
    pub fn set_jailbroken(
        &mut self,
        jailbroken: impl Into<Option<bool>>
    ) -> &mut Self {
        self.device.jailbroken = jailbroken.into();

        self
    }

    /// Set the [orientation](Device::orientation) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_orientation("Vertical");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("Vertical", device.orientation.unwrap());
    /// ```
    pub fn set_orientation<'a>(
        &mut self,
        orientation: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.orientation = orientation.into().map(
            |orientation| orientation.into()
        );

        self
    }

    /// Set the [time](Device::time) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_time("2025-01-02T18:32:32Z");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("2025-01-02T18:32:32Z", device.time.unwrap());
    /// ```
    pub fn set_time<'a>(
        &mut self,
        time: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.time = time.into().map(|time| time.into());

        self
    }

    /// Set the [cpu_abi](Device::cpu_abi) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_cpu_abi(["x86"].to_vec());
    /// 
    /// # let device = builder.build();
    /// # assert_eq!(["x86"].to_vec(), device.cpu_abi.unwrap());
    /// ```
    pub fn set_cpu_abi<'a>(
        &mut self,
        cpu_abi: impl Into<Option<Vec<&'a str>>>
    ) -> &mut Self {
        self.device.cpu_abi = cpu_abi.into().map(|vec| {
            vec.into_iter().map(|item| item.into()).collect()
        });

        self
    }

    /// Set the [runtime_versions](Device::runtime_versions) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_runtime_versions(
    ///     RuntimeVersion::builder()
    ///         .set_go("Home")
    ///         .set_mailman("Knocks")
    ///         .build()
    /// );
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("Home", device.runtime_versions.as_ref().unwrap().go.as_ref().unwrap());
    /// # assert_eq!("Knocks", device.runtime_versions.as_ref().unwrap().mailman.as_ref().unwrap());
    /// ```
    pub fn set_runtime_versions(
        &mut self,
        runtime_versions: impl Into<Option<RuntimeVersion>>
    ) -> &mut Self {
        self.device.runtime_versions = runtime_versions.into();

        self
    }

    /// Set the [manufacturer](Device::manufacturer) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_manufacturer("abcd");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("abcd", device.manufacturer.unwrap());
    /// ```
    pub fn set_mac_catalyst_ios_version<'a>(
        &mut self,
        mac_catalyst_ios_version: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.mac_catalyst_ios_version
            = mac_catalyst_ios_version.into().map(
                |mac_catalyst_ios_version| mac_catalyst_ios_version.into());

        self
    }

    /// Set the [manufacturer](Device::manufacturer) of the device.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::device::Device;
    /// 
    /// let mut builder = Device::builder();
    /// 
    /// builder.set_manufacturer("abcd");
    /// 
    /// # let device = builder.build();
    /// # assert_eq!("abcd", device.manufacturer.unwrap());
    /// ```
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
            .set_hostname(test_device.hostname.as_deref())
            .set_id(test_device.id.as_deref())
            .set_manufacturer(test_device.manufacturer.as_deref())
            .set_model(test_device.model.as_deref())
            .set_model_number(test_device.model_number.as_deref())
            .set_os_name(test_device.os_name.as_deref())
            .set_os_version(test_device.os_version.as_deref())
            .set_free_memory(test_device.free_memory.clone())
            .set_total_memory(test_device.total_memory.clone())
            .set_free_disk(test_device.free_disk.clone())
            .set_browser_name(test_device.browser_name.as_deref())
            .set_browser_version(test_device.browser_version.as_deref())
            .set_jailbroken(test_device.jailbroken.clone())
            .set_orientation(test_device.orientation.as_deref())
            .set_time(test_device.time.as_deref())
            .set_cpu_abi(test_device.cpu_abi.as_ref().map(
                |vec| vec.iter().map(|item| item.as_str()).collect()
            ))
            .set_runtime_versions(test_device.runtime_versions.clone())
            .set_mac_catalyst_ios_version(test_device.mac_catalyst_ios_version.as_deref())
            .build();

        assert_eq!(test_device, device);
    }
}