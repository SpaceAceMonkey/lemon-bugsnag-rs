use serde::Serialize;
use super::RuntimeVersion;

/// Struct corresponding to the `device` key in the BugSnag
/// session API payload.
/// 
/// ```
/// use lemon_bugsnag_rs::session::payload::device::Device;
/// 
/// let device = Device::default();
/// ```
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    /// The local network name the session started on (Server only)
    pub hostname: Option<String>,
    /// Unique ID of the device
    pub id: Option<String>,
    /// Manufacturer of the device (Mobile only)
    pub manufacturer: Option<String>,
    /// Model name of the device (Mobile only)
    pub model: Option<String>,
    /// Model number of the device (Mobile only)
    pub model_number: Option<String>,
    /// Whether the device has been jailbroken (Mobile only)
    pub jailbroken: Option<bool>,
    /// Name of Operating System (Mobile & Server only)
    pub os_name: Option<String>,
    /// Version of Operating System (Mobile & Server only)
    pub os_version: Option<String>,
    /// The user agent of the browser the session started on (Browser only)
    pub user_agent: Option<String>,
    /// The versions of the relevant runtimes, languages and/or frameworks for 
    /// the platform.
    pub runtime_versions: Option<RuntimeVersion>
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl Device {
    /// Retrieve an [DeviceBuilder].
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// 
    /// let mut db = Device::builder();
    /// ```
    pub fn builder() -> DeviceBuilder {
        DeviceBuilder {
            device: Device::default()
        }
    }
}

/// Builder used to generate an [Device] struct.
/// 
/// ```
/// use lemon_bugsnag_rs::session::payload::device::Device;
/// 
/// // Generally, you get the builder this way, rather than creating an
/// // AppBuilder struct manually.
/// let mut db = Device::builder();
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
pub struct DeviceBuilder {
    device: Device
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl DeviceBuilder {
    /// Set the hostname field of the Device struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// 
    /// let mut db = Device::builder();
    /// 
    /// // Give the hostname a value.
    /// db.set_hostname("mailer-1");
    /// 
    /// // Unset the hostname.
    /// db.set_hostname(None);
    /// ```
    pub fn set_hostname<'a>(
        &mut self,
        hostname: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.hostname = hostname.into().map(|item| item.into());

        self
    }

    /// Set the id field of the Device struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// 
    /// let mut db = Device::builder();
    /// 
    /// // Give the ID a value.
    /// db.set_id("sd423e234xd");
    /// 
    /// // Unset the ID.
    /// db.set_id(None);
    /// ```
    pub fn set_id<'a>(
        &mut self,
        id: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.id = id.into().map(|item| item.into());

        self
    }

    /// Set the manufacturer field of the Device struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// 
    /// let mut db = Device::builder();
    /// 
    /// // Give the manufacturer a value.
    /// db.set_manufacturer("Samsung");
    /// 
    /// // Unset the manufacturer.
    /// db.set_manufacturer(None);
    /// ```
    pub fn set_manufacturer<'a>(
        &mut self,
        manufacturer: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.manufacturer = manufacturer.into().map(|item| item.into());

        self
    }

    /// Set the model field of the Device struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// 
    /// let mut db = Device::builder();
    /// 
    /// // Give the model a value.
    /// db.set_model("Galaxy S24");
    /// 
    /// // Unset the model.
    /// db.set_model(None);
    /// ```
    pub fn set_model<'a>(
        &mut self,
        model: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.model = model.into().map(|item| item.into());

        self
    }

    /// Set the model_number field of the Device struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// 
    /// let mut db = Device::builder();
    /// 
    /// // Give the model_number a value.
    /// db.set_model_number("JK03D");
    /// 
    /// // Unset the model_number.
    /// db.set_model_number(None);
    /// ```
    pub fn set_model_number<'a>(
        &mut self,
        model_number: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.model_number = model_number.into().map(|item| item.into());

        self
    }

    /// Set the jailbroken field of the Device struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// 
    /// let mut db = Device::builder();
    /// 
    /// // Give the jailbroken a value.
    /// db.set_jailbroken(true);
    /// 
    /// // Unset the jailbroken.
    /// db.set_jailbroken(None);
    /// ```
    pub fn set_jailbroken(
      &mut self,
      jailbroken: impl Into<Option<bool>>
  ) -> &mut Self {
      self.device.jailbroken = jailbroken.into();

      self
  }

    /// Set the os_name field of the Device struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// 
    /// let mut db = Device::builder();
    /// 
    /// // Give the os_name a value.
    /// db.set_os_name("OS X");
    /// 
    /// // Unset the os_name.
    /// db.set_os_name(None);
    /// ```
    pub fn set_os_name<'a>(
        &mut self,
        os_name: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.os_name = os_name.into().map(|item| item.into());

        self
    }

    /// Set the os_version field of the Device struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// 
    /// let mut db = Device::builder();
    /// 
    /// // Give the os_version a value.
    /// db.set_os_version("13.2.4");
    /// 
    /// // Unset the os_version.
    /// db.set_os_version(None);
    /// ```
    pub fn set_os_version<'a>(
        &mut self,
        os_version: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.device.os_version = os_version.into().map(|item| item.into());

        self
    }

    /// Set the user_agent field of the Device struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// 
    /// let mut db = Device::builder();
    /// 
    /// // Give the user_agent a value.
    /// db.set_user_agent(
    ///     "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_12_1) 
    ///     AppleWebKit/537.36 (KHTML, like Gecko) Chrome/54.0.2840.98 
    ///     Safari/537.36"
    /// );
    /// 
    /// // Unset the user_agent.
    /// db.set_user_agent(None);
    /// ```
    pub fn set_user_agent<'a>(
      &mut self,
      user_agent: impl Into<Option<&'a str>>
  ) -> &mut Self {
      self.device.user_agent = user_agent.into().map(|item| item.into());

      self
  }

    /// Set the runtime_versions field of the Device struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    /// 
    /// let mut db = Device::builder();
    /// 
    /// // Give the runtime_versions a value.
    /// db.set_runtime_versions(RuntimeVersion::default());
    /// 
    /// // Unset the runtime_versions.
    /// db.set_runtime_versions(None);
    /// ```
    pub fn set_runtime_versions(
      &mut self,
      runtime_versions: impl Into<Option<RuntimeVersion>>
  ) -> &mut Self {
      self.device.runtime_versions = runtime_versions.into();

      self
  }

    /// Generate an [Device] struct using the options you set using the builder
    /// 
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    /// 
    /// let mut db = Device::builder();
    /// 
    /// db.set_hostname("mailer-1")
    ///     .set_id("fd124e87760c4281aef")
    ///     .set_manufacturer("Apple")
    ///     .set_model("iPad4,4")
    ///     .set_model_number("J85AP")
    ///     .set_jailbroken(false)
    ///     .set_os_name("OpenBSD")
    ///     .set_os_version("10.12.2")
    ///     .set_user_agent("
    ///         Mozilla/5.0 (Macintosh; Intel Mac OS X 10_12_1) 
    ///         AppleWebKit/537.36 (KHTML, like Gecko) Chrome/54.0.2840.98 
    ///         Safari/537.36
    ///     ")
    ///     .set_runtime_versions(RuntimeVersion::default());
    /// 
    /// let device = db.build();
    /// ```
    pub fn build(&self) -> Device {
        self.device.clone()
    }
}

#[cfg(test)]
mod test {
    #[cfg(feature = "optional-builders")]
    #[test]
    pub fn test_device_builder() {
        use super::Device;
        use crate::session::payload::device::RuntimeVersion;

        let reference_device = Device {
            hostname: Some("Test host".into()),
            id: Some("f4sc79aC709".into()),
            manufacturer: Some("Linux".into()),
            model: Some("iPad 4".into()),
            model_number: Some("ABC".into()),
            jailbroken: true.into(),
            os_name: Some("iOS".into()),
            os_version: Some("14.4.2".into()),
            user_agent: Some("Fake user agent".into()),
            runtime_versions: Some(RuntimeVersion {
                android_api_level: Some("1.0.0".to_string()),
                bottle: Some("2.0.0".to_string()),
                celery: Some("3.0.0".to_string()),
                clang_version: Some("4.0.0".to_string()),
                cocos2dx: Some("5.0.0".to_string()),
                delayed_job: Some("6.0.0".to_string()),
                django: Some("7.0.0".to_string()),
                dotnet: Some("8.0.0".to_string()),
                dotnet_api_compatibility: Some("1.0.0".to_string()),
                dotnet_clr: Some("9.0.0".to_string()),
                dotnet_scripting_runtime: Some("1.0.0".to_string()),
                event_machine: Some("10.0.0".to_string()),
                flask: Some("11.0.0".to_string()),
                gin: Some("12.0.0".to_string()),
                go: Some("13.0.0".to_string()),
                java_type: Some("14.0.0".to_string()),
                java_version: Some("15.0.0".to_string()),
                jruby: Some("16.0.0".to_string()),
                laravel: Some("17.0.0".to_string()),
                lumen: Some("18.0.0".to_string()),
                magento: Some("19.0.0".to_string()),
                mailman: Some("20.0.0".to_string()),
                martini: Some("21.0.0".to_string()),
                negroni: Some("22.0.0".to_string()),
                node: Some("23.0.0".to_string()),
                os_build: Some("24.0.0".to_string()),
                php: Some("25.0.0".to_string()),
                python: Some("26.0.0".to_string()),
                que: Some("27.0.0".to_string()),
                rack: Some("28.0.0".to_string()),
                rails: Some("29.0.0".to_string()),
                rake: Some("30.0.0".to_string()),
                react_native: Some("31.0.0".to_string()),
                react_native_js_engine: Some("32.0.0".to_string()),
                resque: Some("33.0.0".to_string()),
                revel: Some("34.0.0".to_string()),
                ruby: Some("35.0.0".to_string()),
                shoryoken: Some("36.0.0".to_string()),
                sidekiq: Some("37.0.0".to_string()),
                silex: Some("38.0.0".to_string()),
                sinatra: Some("39.0.0".to_string()),
                spring_boot: Some("40.0.0".to_string()),
                spring_framework: Some("41.0.0".to_string()),
                swift: Some("42.0.0".to_string()),
                symfony: Some("43.0.0".to_string()),
                tornado: Some("44.0.0".to_string()),
                unity: Some("45.0.0".to_string()),
                unity_scripting_backend: Some("46.0.0".to_string()),
                wordpress: Some("47.0.0".to_string()),
            })
        };

        let reference_runtime_versions =
            reference_device.runtime_versions.clone().unwrap();
            
        Device::builder()
            .set_hostname(reference_device.hostname.as_deref().clone())
            .set_id(reference_device.id.as_deref().clone())
            .set_jailbroken(reference_device.jailbroken)
            .set_manufacturer(reference_device.manufacturer.as_deref().clone())
            .set_model(reference_device.model.as_deref().clone())
            .set_model_number(reference_device.model_number.as_deref().clone())
            .set_os_name(reference_device.os_name.as_deref().clone())
            .set_os_version(reference_device.os_version.as_deref().clone())
            .set_runtime_versions(
                RuntimeVersion {
                    android_api_level: reference_runtime_versions
                        .android_api_level.clone(),
                    bottle: reference_runtime_versions.bottle.clone(),
                    celery: reference_runtime_versions.celery.clone(),
                    clang_version: reference_runtime_versions
                        .clang_version.clone(),
                    cocos2dx: reference_runtime_versions.cocos2dx.clone(),
                    delayed_job: reference_runtime_versions.delayed_job.clone(),
                    django: reference_runtime_versions.django.clone(),
                    dotnet: reference_runtime_versions.dotnet.clone(),
                    dotnet_api_compatibility: reference_runtime_versions
                        .dotnet_api_compatibility.clone(),
                    dotnet_clr: reference_runtime_versions.dotnet_clr.clone(),
                    dotnet_scripting_runtime: reference_runtime_versions
                        .dotnet_scripting_runtime.clone(),
                    event_machine: reference_runtime_versions
                        .event_machine.clone(),
                    flask: reference_runtime_versions.flask.clone(),
                    gin: reference_runtime_versions.gin.clone(),
                    go: reference_runtime_versions.go.clone(),
                    java_type: reference_runtime_versions.java_type.clone(),
                    java_version: reference_runtime_versions
                        .java_version.clone(),
                    jruby: reference_runtime_versions.jruby.clone(),
                    laravel: reference_runtime_versions.laravel.clone(),
                    lumen: reference_runtime_versions.lumen.clone(),
                    magento: reference_runtime_versions.magento.clone(),
                    mailman: reference_runtime_versions.mailman.clone(),
                    martini: reference_runtime_versions.martini.clone(),
                    negroni: reference_runtime_versions.negroni.clone(),
                    node: reference_runtime_versions.node.clone(),
                    os_build: reference_runtime_versions.os_build.clone(),
                    php: reference_runtime_versions.php.clone(),
                    python: reference_runtime_versions.python.clone(),
                    que: reference_runtime_versions.que.clone(),
                    rack: reference_runtime_versions.rack.clone(),
                    rails: reference_runtime_versions.rails.clone(),
                    rake: reference_runtime_versions.rake.clone(),
                    react_native: reference_runtime_versions
                        .react_native.clone(),
                    react_native_js_engine: reference_runtime_versions
                        .react_native_js_engine.clone(),
                    resque: reference_runtime_versions.resque.clone(),
                    revel: reference_runtime_versions.revel.clone(),
                    ruby: reference_runtime_versions.ruby.clone(),
                    shoryoken: reference_runtime_versions.shoryoken.clone(),
                    sidekiq: reference_runtime_versions.sidekiq.clone(),
                    silex: reference_runtime_versions.silex.clone(),
                    sinatra: reference_runtime_versions.sinatra.clone(),
                    spring_boot: reference_runtime_versions.spring_boot.clone(),
                    spring_framework: reference_runtime_versions
                        .spring_framework.clone(),
                    swift: reference_runtime_versions.swift.clone(),
                    symfony: reference_runtime_versions.symfony.clone(),
                    tornado: reference_runtime_versions.tornado.clone(),
                    unity: reference_runtime_versions.unity.clone(),
                    unity_scripting_backend: reference_runtime_versions
                        .unity_scripting_backend.clone(),
                    wordpress: reference_runtime_versions.wordpress.clone(),
                }
            )
            .set_user_agent("Fake user agent")
            .build();
    }
}
