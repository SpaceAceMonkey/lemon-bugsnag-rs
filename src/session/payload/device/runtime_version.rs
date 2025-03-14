use serde::Serialize;

/// Struct corresponding to the `device` key in the BugSnag
/// session API payload.
///
/// ```
/// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
///
/// let device = RuntimeVersion::default();
/// ```
#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeVersion {
    /// The Android API level (Android only).
    pub android_api_level: Option<String>,
    /// Bottle framework version (Python only).
    pub bottle: Option<String>,
    /// Celery task queue version (Python only).
    pub celery: Option<String>,
    /// Clang compiler version (iOS/tvOS/macOS only).
    pub clang_version: Option<String>,
    /// Cocos2d-x framework version (Cocos2d-x only).
    pub cocos2dx: Option<String>,
    /// Delayed Job framework version (Ruby only).
    pub delayed_job: Option<String>,
    /// Django framework version (Python only).
    pub django: Option<String>,
    /// Description of the framework (.NET only).
    pub dotnet: Option<String>,
    /// .NET API compatibility level (Unity only).
    pub dotnet_api_compatibility: Option<String>,
    /// Version of .NET Common Language Runtime (.NET only).
    pub dotnet_clr: Option<String>,
    /// NET scripting runtime version (Unity only).
    pub dotnet_scripting_runtime: Option<String>,
    /// EventMachine library version (Ruby only).
    pub event_machine: Option<String>,
    /// Flask framework version (Python only).
    pub flask: Option<String>,
    /// Gin framework version (Go only).
    pub gin: Option<String>,
    /// Go language version (Go only).
    pub go: Option<String>,
    /// Java platform implementation type (Java only).
    pub java_type: Option<String>,
    /// Java runtime version (Java only).
    pub java_version: Option<String>,
    /// Version of JRuby (Ruby only).
    pub jruby: Option<String>,
    /// Laravel framework version (PHP only).
    pub laravel: Option<String>,
    /// Lumen framework version (PHP only).
    pub lumen: Option<String>,
    /// Magento platform version (PHP only).
    pub magento: Option<String>,
    /// Mailman framework version (Ruby only).
    pub mailman: Option<String>,
    /// Martini framework version (Go only).
    pub martini: Option<String>,
    /// Negroni framework version (Go only).
    pub negroni: Option<String>,
    /// Node.js version (Javascript only).
    pub node: Option<String>,
    /// Build number of the OS (iOS/tvOS/macOS only).
    pub os_build: Option<String>,
    /// Version of PHP (PHP only).
    pub php: Option<String>,
    /// Version of Python (Python only).
    pub python: Option<String>,
    /// Que job queue version (Ruby only).
    pub que: Option<String>,
    /// Rack webserver version (Ruby only).
    pub rack: Option<String>,
    /// Ruby on Rails version (Ruby only).
    pub rails: Option<String>,
    /// Rake tool version (Ruby only).
    pub rake: Option<String>,
    /// Version of React Native (React Native only).
    pub react_native: Option<String>,
    /// Javascript engine type (React Native/Expo only).
    pub react_native_js_engine: Option<String>,
    /// Resque library version (Ruby only).
    pub resque: Option<String>,
    /// Revel framework version (Go only).
    pub revel: Option<String>,
    /// Version of Ruby (Ruby only).
    pub ruby: Option<String>,
    /// Shoryoken framework version (Ruby only).
    pub shoryoken: Option<String>,
    /// Sidekiq scheduler version (Ruby only).
    pub sidekiq: Option<String>,
    /// Silex framework version (PHP only).
    pub silex: Option<String>,
    /// Sinatra DSL version (Ruby only).
    pub sinatra: Option<String>,
    /// Spring Boot framework version (Java only).
    pub spring_boot: Option<String>,
    /// Spring framework version (Java only).
    pub spring_framework: Option<String>,
    /// Swift language version (iOS/tvOS/macOS only).
    pub swift: Option<String>,
    /// Symfony framework version (PHP only).
    pub symfony: Option<String>,
    /// Tornado framework version (Python only).
    pub tornado: Option<String>,
    /// Version of Unity.
    pub unity: Option<String>,
    /// The Unity scripting backend - Mono or IL2CPP (Unity only)
    pub unity_scripting_backend: Option<String>,
    /// Wordpress version (PHP only).
    pub wordpress: Option<String>,
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]

impl RuntimeVersion {
    /// Retrieve an [RuntimeVersionBuilder].
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    /// ```
    pub fn builder() -> RuntimeVersionBuilder {
        RuntimeVersionBuilder {
            runtime_version: RuntimeVersion::default(),
        }
    }
}

/// Builder used to generate an [RuntimeVersion] struct.
///
/// ```
/// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
///
/// // Generally, you get the builder this way, rather than creating an
/// // AppBuilder struct manually.
/// let mut rtb = RuntimeVersion::builder();
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
pub struct RuntimeVersionBuilder {
    runtime_version: RuntimeVersion,
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl RuntimeVersionBuilder {
    /// Set the android_api_level field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the android_api_level a value.
    /// rtb.set_android_api_level("0.1.2");
    ///
    /// // Unset the android_api_level.
    /// rtb.set_android_api_level(None);
    /// ```
    pub fn set_android_api_level<'a>(
        &mut self,
        android_api_level: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.android_api_level =
            android_api_level.into().map(|item| item.into());

        self
    }

    /// Set the bottle field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the bottle a value.
    /// rtb.set_bottle("0.1.3");
    ///
    /// // Unset the bottle.
    /// rtb.set_bottle(None);
    /// ```
    pub fn set_bottle<'a>(
        &mut self,
        bottle: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.bottle = bottle.into().map(|item| item.into());

        self
    }

    /// Set the celery field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the celery a value.
    /// rtb.set_celery("0.1.3");
    ///
    /// // Unset the celery.
    /// rtb.set_celery(None);
    /// ```
    pub fn set_celery<'a>(
        &mut self,
        celery: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.celery = celery.into().map(|item| item.into());

        self
    }

    /// Set the clang_version field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the clang_version a value.
    /// rtb.set_clang_version("0.1.4");
    ///
    /// // Unset the clang_version.
    /// rtb.set_clang_version(None);
    /// ```
    pub fn set_clang_version<'a>(
        &mut self,
        clang_version: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.clang_version =
            clang_version.into().map(|item| item.into());

        self
    }

    /// Set the cocos2dx field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the cocos2dx a value.
    /// rtb.set_cocos2dx("0.1.5");
    ///
    /// // Unset the cocos2dx.
    /// rtb.set_cocos2dx(None);
    /// ```
    pub fn set_cocos2dx<'a>(
        &mut self,
        cocos2dx: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.cocos2dx = cocos2dx.into().map(|item| item.into());

        self
    }

    /// Set the delayed_job field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the delayed_job a value.
    /// rtb.set_delayed_job("0.1.6");
    ///
    /// // Unset the delayed_job.
    /// rtb.set_delayed_job(None);
    /// ```
    pub fn set_delayed_job<'a>(
        &mut self,
        delayed_job: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.delayed_job =
            delayed_job.into().map(|item| item.into());

        self
    }

    /// Set the django field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the django a value.
    /// rtb.set_django("0.1.7");
    ///
    /// // Unset the django.
    /// rtb.set_django(None);
    /// ```
    pub fn set_django<'a>(
        &mut self,
        django: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.django = django.into().map(|item| item.into());

        self
    }

    /// Set the dotnet field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the dotnet a value.
    /// rtb.set_dotnet("0.1.8");
    ///
    /// // Unset the dotnet.
    /// rtb.set_dotnet(None);
    /// ```
    pub fn set_dotnet<'a>(
        &mut self,
        dotnet: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.dotnet = dotnet.into().map(|item| item.into());

        self
    }

    /// Set the dotnet_api_compatibility field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the dotnet_api_compatibility a value.
    /// rtb.set_dotnet_api_compatibility("0.1.9");
    ///
    /// // Unset the dotnet_api_compatibility.
    /// rtb.set_dotnet_api_compatibility(None);
    /// ```
    pub fn set_dotnet_api_compatibility<'a>(
        &mut self,
        dotnet_api_compatibility: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.dotnet_api_compatibility =
            dotnet_api_compatibility.into().map(|item| item.into());

        self
    }

    /// Set the dotnet_clr field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the dotnet_clr a value.
    /// rtb.set_dotnet_clr("0.2.0");
    ///
    /// // Unset the dotnet_clr.
    /// rtb.set_dotnet_clr(None);
    /// ```
    pub fn set_dotnet_clr<'a>(
        &mut self,
        dotnet_clr: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.dotnet_clr =
            dotnet_clr.into().map(|item| item.into());

        self
    }

    /// Set the dotnet_scripting_runtime field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the dotnet_scripting_runtime a value.
    /// rtb.set_dotnet_scripting_runtime("0.2.1");
    ///
    /// // Unset the dotnet_scripting_runtime.
    /// rtb.set_dotnet_scripting_runtime(None);
    /// ```
    pub fn set_dotnet_scripting_runtime<'a>(
        &mut self,
        dotnet_scripting_runtime: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.dotnet_scripting_runtime =
            dotnet_scripting_runtime.into().map(|item| item.into());

        self
    }

    /// Set the event_machine field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the event_machine a value.
    /// rtb.set_event_machine("0.2.2");
    ///
    /// // Unset the event_machine.
    /// rtb.set_event_machine(None);
    /// ```
    pub fn set_event_machine<'a>(
        &mut self,
        event_machine: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.event_machine =
            event_machine.into().map(|item| item.into());

        self
    }

    /// Set the flask field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the flask a value.
    /// rtb.set_flask("0.2.3");
    ///
    /// // Unset the flask.
    /// rtb.set_flask(None);
    /// ```
    pub fn set_flask<'a>(
        &mut self,
        flask: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.flask = flask.into().map(|item| item.into());

        self
    }

    /// Set the gin field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the gin a value.
    /// rtb.set_gin("0.2.4");
    ///
    /// // Unset the gin.
    /// rtb.set_gin(None);
    /// ```
    pub fn set_gin<'a>(
        &mut self,
        gin: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.gin = gin.into().map(|item| item.into());

        self
    }

    /// Set the go field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the go a value.
    /// rtb.set_go("0.2.5");
    ///
    /// // Unset the go.
    /// rtb.set_go(None);
    /// ```
    pub fn set_go<'a>(&mut self, go: impl Into<Option<&'a str>>) -> &mut Self {
        self.runtime_version.go = go.into().map(|item| item.into());

        self
    }

    /// Set the java_type field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the java_type a value.
    /// rtb.set_java_type("0.2.6");
    ///
    /// // Unset the java_type.
    /// rtb.set_java_type(None);
    /// ```
    pub fn set_java_type<'a>(
        &mut self,
        java_type: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.java_type =
            java_type.into().map(|item| item.into());

        self
    }

    /// Set the java_version field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the java_version a value.
    /// rtb.set_java_version("0.2.7");
    ///
    /// // Unset the java_version.
    /// rtb.set_java_version(None);
    /// ```
    pub fn set_java_version<'a>(
        &mut self,
        java_version: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.java_version =
            java_version.into().map(|item| item.into());

        self
    }

    /// Set the jruby field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the jruby a value.
    /// rtb.set_jruby("0.2.8");
    ///
    /// // Unset the jruby.
    /// rtb.set_jruby(None);
    /// ```
    pub fn set_jruby<'a>(
        &mut self,
        jruby: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.jruby = jruby.into().map(|item| item.into());

        self
    }

    /// Set the laravel field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the laravel a value.
    /// rtb.set_laravel("0.2.9");
    ///
    /// // Unset the laravel.
    /// rtb.set_laravel(None);
    /// ```
    pub fn set_laravel<'a>(
        &mut self,
        laravel: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.laravel = laravel.into().map(|item| item.into());

        self
    }

    /// Set the lumen field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the lumen a value.
    /// rtb.set_lumen("0.3.1");
    ///
    /// // Unset the lumen.
    /// rtb.set_lumen(None);
    /// ```
    pub fn set_lumen<'a>(
        &mut self,
        lumen: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.lumen = lumen.into().map(|item| item.into());

        self
    }

    /// Set the magento field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the magento a value.
    /// rtb.set_magento("0.3.2");
    ///
    /// // Unset the magento.
    /// rtb.set_magento(None);
    /// ```
    pub fn set_magento<'a>(
        &mut self,
        magento: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.magento = magento.into().map(|item| item.into());

        self
    }

    /// Set the mailman field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the mailman a value.
    /// rtb.set_mailman("0.3.3");
    ///
    /// // Unset the mailman.
    /// rtb.set_mailman(None);
    /// ```
    pub fn set_mailman<'a>(
        &mut self,
        mailman: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.mailman = mailman.into().map(|item| item.into());

        self
    }

    /// Set the martini field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the martini a value.
    /// rtb.set_martini("0.3.4");
    ///
    /// // Unset the martini.
    /// rtb.set_martini(None);
    /// ```
    pub fn set_martini<'a>(
        &mut self,
        martini: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.martini = martini.into().map(|item| item.into());

        self
    }

    /// Set the negroni field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the negroni a value.
    /// rtb.set_negroni("0.3.5");
    ///
    /// // Unset the negroni.
    /// rtb.set_negroni(None);
    /// ```
    pub fn set_negroni<'a>(
        &mut self,
        negroni: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.negroni = negroni.into().map(|item| item.into());

        self
    }

    /// Set the node field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the node a value.
    /// rtb.set_node("0.3.6");
    ///
    /// // Unset the node.
    /// rtb.set_node(None);
    /// ```
    pub fn set_node<'a>(
        &mut self,
        node: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.node = node.into().map(|item| item.into());

        self
    }

    /// Set the os_build field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the os_build a value.
    /// rtb.set_os_build("0.3.7");
    ///
    /// // Unset the os_build.
    /// rtb.set_os_build(None);
    /// ```
    pub fn set_os_build<'a>(
        &mut self,
        os_build: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.os_build = os_build.into().map(|item| item.into());

        self
    }

    /// Set the php field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the php a value.
    /// rtb.set_php("0.3.8");
    ///
    /// // Unset the php.
    /// rtb.set_php(None);
    /// ```
    pub fn set_php<'a>(
        &mut self,
        php: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.php = php.into().map(|item| item.into());

        self
    }

    /// Set the python field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the python a value.
    /// rtb.set_python("0.3.9");
    ///
    /// // Unset the python.
    /// rtb.set_python(None);
    /// ```
    pub fn set_python<'a>(
        &mut self,
        python: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.python = python.into().map(|item| item.into());

        self
    }

    /// Set the que field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the que a value.
    /// rtb.set_que("0.4.1");
    ///
    /// // Unset the que.
    /// rtb.set_que(None);
    /// ```
    pub fn set_que<'a>(
        &mut self,
        que: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.que = que.into().map(|item| item.into());

        self
    }

    /// Set the rack field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the rack a value.
    /// rtb.set_rack("0.4.2");
    ///
    /// // Unset the rack.
    /// rtb.set_rack(None);
    /// ```
    pub fn set_rack<'a>(
        &mut self,
        rack: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.rack = rack.into().map(|item| item.into());

        self
    }

    /// Set the rails field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the rails a value.
    /// rtb.set_rails("0.4.3");
    ///
    /// // Unset the rails.
    /// rtb.set_rails(None);
    /// ```
    pub fn set_rails<'a>(
        &mut self,
        rails: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.rails = rails.into().map(|item| item.into());

        self
    }

    /// Set the rake field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the rake a value.
    /// rtb.set_rake("0.4.4");
    ///
    /// // Unset the rake.
    /// rtb.set_rake(None);
    /// ```
    pub fn set_rake<'a>(
        &mut self,
        rake: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.rake = rake.into().map(|item| item.into());

        self
    }

    /// Set the react_native field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the react_native a value.
    /// rtb.set_react_native("0.4.5");
    ///
    /// // Unset the react_native.
    /// rtb.set_react_native(None);
    /// ```
    pub fn set_react_native<'a>(
        &mut self,
        react_native: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.react_native =
            react_native.into().map(|item| item.into());

        self
    }

    /// Set the react_native_js_engine field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the bottle a value.
    /// rtb.set_bottle("0.4.6");
    ///
    /// // Unset the bottle.
    /// rtb.set_bottle(None);
    /// ```
    pub fn set_react_native_js_engine<'a>(
        &mut self,
        react_native_js_engine: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.react_native_js_engine =
            react_native_js_engine.into().map(|item| item.into());

        self
    }

    /// Set the resque field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the resque a value.
    /// rtb.set_resque("0.4.7");
    ///
    /// // Unset the resque.
    /// rtb.set_resque(None);
    /// ```
    pub fn set_resque<'a>(
        &mut self,
        resque: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.resque = resque.into().map(|item| item.into());

        self
    }

    /// Set the revel field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the revel a value.
    /// rtb.set_revel("0.4.8");
    ///
    /// // Unset the revel.
    /// rtb.set_revel(None);
    /// ```
    pub fn set_revel<'a>(
        &mut self,
        revel: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.revel = revel.into().map(|item| item.into());

        self
    }

    /// Set the ruby field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the ruby a value.
    /// rtb.set_ruby("0.4.9");
    ///
    /// // Unset the ruby.
    /// rtb.set_ruby(None);
    /// ```
    pub fn set_ruby<'a>(
        &mut self,
        ruby: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.ruby = ruby.into().map(|item| item.into());

        self
    }

    /// Set the shoryoken field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the shoryoken a value.
    /// rtb.set_shoryoken("0.5.0");
    ///
    /// // Unset the shoryoken.
    /// rtb.set_shoryoken(None);
    /// ```
    pub fn set_shoryoken<'a>(
        &mut self,
        shoryoken: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.shoryoken =
            shoryoken.into().map(|item| item.into());

        self
    }

    /// Set the sidekiq field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the sidekiq a value.
    /// rtb.set_sidekiq("0.5.1");
    ///
    /// // Unset the sidekiq.
    /// rtb.set_sidekiq(None);
    /// ```
    pub fn set_sidekiq<'a>(
        &mut self,
        sidekiq: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.sidekiq = sidekiq.into().map(|item| item.into());

        self
    }

    /// Set the silex field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the silex a value.
    /// rtb.set_silex("0.5.2");
    ///
    /// // Unset the silex.
    /// rtb.set_silex(None);
    /// ```
    pub fn set_silex<'a>(
        &mut self,
        silex: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.silex = silex.into().map(|item| item.into());

        self
    }

    /// Set the sinatra field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the sinatra a value.
    /// rtb.set_sinatra("0.5.3");
    ///
    /// // Unset the sinatra.
    /// rtb.set_sinatra(None);
    /// ```
    pub fn set_sinatra<'a>(
        &mut self,
        sinatra: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.sinatra = sinatra.into().map(|item| item.into());

        self
    }

    /// Set the spring_boot field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the spring_boot a value.
    /// rtb.set_spring_boot("0.5.4");
    ///
    /// // Unset the spring_boot.
    /// rtb.set_spring_boot(None);
    /// ```
    pub fn set_spring_boot<'a>(
        &mut self,
        spring_boot: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.spring_boot =
            spring_boot.into().map(|item| item.into());

        self
    }

    /// Set the spring_framework field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the spring_framework a value.
    /// rtb.set_spring_framework("0.5.5");
    ///
    /// // Unset the spring_framework.
    /// rtb.set_spring_framework(None);
    /// ```
    pub fn set_spring_framework<'a>(
        &mut self,
        spring_framework: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.spring_framework =
            spring_framework.into().map(|item| item.into());

        self
    }

    /// Set the swift field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the swift a value.
    /// rtb.set_swift("0.5.6");
    ///
    /// // Unset the swift.
    /// rtb.set_swift(None);
    /// ```
    pub fn set_swift<'a>(
        &mut self,
        swift: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.swift = swift.into().map(|item| item.into());

        self
    }

    /// Set the symfony field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the symfony a value.
    /// rtb.set_symfony("0.5.7");
    ///
    /// // Unset the symfony.
    /// rtb.set_symfony(None);
    /// ```
    pub fn set_symfony<'a>(
        &mut self,
        symfony: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.symfony = symfony.into().map(|item| item.into());

        self
    }

    /// Set the tornado field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the tornado a value.
    /// rtb.set_tornado("0.5.8");
    ///
    /// // Unset the tornado.
    /// rtb.set_tornado(None);
    /// ```
    pub fn set_tornado<'a>(
        &mut self,
        tornado: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.tornado = tornado.into().map(|item| item.into());

        self
    }

    /// Set the unity field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the unity a value.
    /// rtb.set_unity("0.5.9");
    ///
    /// // Unset the unity.
    /// rtb.set_unity(None);
    /// ```
    pub fn set_unity<'a>(
        &mut self,
        unity: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.unity = unity.into().map(|item| item.into());

        self
    }

    /// Set the unity_scripting_backend field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the unity_scripting_backend a value.
    /// rtb.set_unity_scripting_backend("0.6.0");
    ///
    /// // Unset the unity_scripting_backend.
    /// rtb.set_unity_scripting_backend(None);
    /// ```
    pub fn set_unity_scripting_backend<'a>(
        &mut self,
        unity_scripting_backend: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.unity_scripting_backend =
            unity_scripting_backend.into().map(|item| item.into());

        self
    }

    /// Set the wordpress field of the RuntimeVersion struct.
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// // Give the wordpress a value.
    /// rtb.set_wordpress("0.6.1");
    ///
    /// // Unset the wordpress.
    /// rtb.set_wordpress(None);
    /// ```
    pub fn set_wordpress<'a>(
        &mut self,
        wordpress: impl Into<Option<&'a str>>,
    ) -> &mut Self {
        self.runtime_version.wordpress =
            wordpress.into().map(|item| item.into());

        self
    }

    /// Generate an [RuntimeVersion] struct using the options you set using the
    /// builder
    ///
    /// ```
    /// use lemon_bugsnag_rs::session::payload::device::Device;
    /// use lemon_bugsnag_rs::session::payload::device::RuntimeVersion;
    ///
    /// let mut rtb = RuntimeVersion::builder();
    ///
    /// rtb.set_android_api_level("0.1.0")
    ///     .set_bottle("0.1.0")
    ///     .set_celery("0.1.0")
    ///     .set_clang_version("0.1.0")
    ///     .set_cocos2dx("0.1.0")
    ///     .set_delayed_job("0.1.0")
    ///     .set_django("0.1.0")
    ///     .set_dotnet("0.1.0")
    ///     .set_dotnet_api_compatibility("0.1.0")
    ///     .set_dotnet_clr("0.1.0")
    ///     .set_dotnet_scripting_runtime("0.1.0")
    ///     .set_event_machine("0.1.0")
    ///     .set_flask("0.1.0")
    ///     .set_gin("0.1.0")
    ///     .set_go("0.1.0")
    ///     .set_java_type("0.1.0")
    ///     .set_java_version("0.1.0")
    ///     .set_jruby("0.1.0")
    ///     .set_laravel("0.1.0")
    ///     .set_lumen("0.1.0")
    ///     .set_magento("0.1.0")
    ///     .set_mailman("0.1.0")
    ///     .set_martini("0.1.0")
    ///     .set_negroni("0.1.0")
    ///     .set_node("0.1.0")
    ///     .set_os_build("0.1.0")
    ///     .set_php("0.1.0")
    ///     .set_python("0.1.0")
    ///     .set_que("0.1.0")
    ///     .set_rack("0.1.0")
    ///     .set_rails("0.1.0")
    ///     .set_rake("0.1.0")
    ///     .set_react_native("0.1.0")
    ///     .set_react_native_js_engine("0.1.0")
    ///     .set_resque("0.1.0")
    ///     .set_revel("0.1.0")
    ///     .set_ruby("0.1.0")
    ///     .set_shoryoken("0.1.0")
    ///     .set_sidekiq("0.1.0")
    ///     .set_silex("0.1.0")
    ///     .set_sinatra("0.1.0")
    ///     .set_spring_boot("0.1.0")
    ///     .set_spring_framework("0.1.0")
    ///     .set_swift("0.1.0")
    ///     .set_symfony("0.1.0")
    ///     .set_tornado("0.1.0")
    ///     .set_unity("0.1.0")
    ///     .set_unity_scripting_backend("0.1.0")
    ///     .set_wordpress("0.1.0");
    ///
    /// let runtime_version = rtb.build();
    /// ```
    pub fn build(&self) -> RuntimeVersion {
        self.runtime_version.clone()
    }
}

#[cfg(test)]
mod test {
    #[cfg(feature = "optional-builders")]
    #[test]
    pub fn test_runtime_version_builder() {
        use super::RuntimeVersion;
        let reference_runtime_version = RuntimeVersion {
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
        };
        let reference_runtime_version_clone = reference_runtime_version.clone();

        let runtime_version = RuntimeVersion::builder()
            .set_android_api_level(
                reference_runtime_version
                    .android_api_level
                    .as_deref()
                    .clone(),
            )
            .set_bottle(reference_runtime_version.bottle.as_deref().clone())
            .set_celery(reference_runtime_version.celery.as_deref().clone())
            .set_clang_version(
                reference_runtime_version.clang_version.as_deref().clone(),
            )
            .set_cocos2dx(reference_runtime_version.cocos2dx.as_deref().clone())
            .set_delayed_job(
                reference_runtime_version.delayed_job.as_deref().clone(),
            )
            .set_django(reference_runtime_version.django.as_deref().clone())
            .set_dotnet(reference_runtime_version.dotnet.as_deref().clone())
            .set_dotnet_api_compatibility(
                reference_runtime_version
                    .dotnet_api_compatibility
                    .as_deref()
                    .clone(),
            )
            .set_dotnet_clr(
                reference_runtime_version.dotnet_clr.as_deref().clone(),
            )
            .set_dotnet_scripting_runtime(
                reference_runtime_version
                    .dotnet_scripting_runtime
                    .as_deref()
                    .clone(),
            )
            .set_event_machine(
                reference_runtime_version.event_machine.as_deref().clone(),
            )
            .set_flask(reference_runtime_version.flask.as_deref().clone())
            .set_gin(reference_runtime_version.gin.as_deref().clone())
            .set_go(reference_runtime_version.go.as_deref().clone())
            .set_java_type(
                reference_runtime_version.java_type.as_deref().clone(),
            )
            .set_java_version(
                reference_runtime_version.java_version.as_deref().clone(),
            )
            .set_jruby(reference_runtime_version.jruby.as_deref().clone())
            .set_laravel(reference_runtime_version.laravel.as_deref().clone())
            .set_lumen(reference_runtime_version.lumen.as_deref().clone())
            .set_magento(reference_runtime_version.magento.as_deref().clone())
            .set_mailman(reference_runtime_version.mailman.as_deref().clone())
            .set_martini(reference_runtime_version.martini.as_deref().clone())
            .set_negroni(reference_runtime_version.negroni.as_deref().clone())
            .set_node(reference_runtime_version.node.as_deref().clone())
            .set_os_build(reference_runtime_version.os_build.as_deref().clone())
            .set_php(reference_runtime_version.php.as_deref().clone())
            .set_python(reference_runtime_version.python.as_deref().clone())
            .set_que(reference_runtime_version.que.as_deref().clone())
            .set_rack(reference_runtime_version.rack.as_deref().clone())
            .set_rails(reference_runtime_version.rails.as_deref().clone())
            .set_rake(reference_runtime_version.rake.as_deref().clone())
            .set_react_native(
                reference_runtime_version.react_native.as_deref().clone(),
            )
            .set_react_native_js_engine(
                reference_runtime_version
                    .react_native_js_engine
                    .as_deref()
                    .clone(),
            )
            .set_resque(reference_runtime_version.resque.as_deref().clone())
            .set_revel(reference_runtime_version.revel.as_deref().clone())
            .set_ruby(reference_runtime_version.ruby.as_deref().clone())
            .set_shoryoken(
                reference_runtime_version.shoryoken.as_deref().clone(),
            )
            .set_sidekiq(reference_runtime_version.sidekiq.as_deref().clone())
            .set_silex(reference_runtime_version.silex.as_deref().clone())
            .set_sinatra(reference_runtime_version.sinatra.as_deref().clone())
            .set_spring_boot(
                reference_runtime_version.spring_boot.as_deref().clone(),
            )
            .set_spring_framework(
                reference_runtime_version
                    .spring_framework
                    .as_deref()
                    .clone(),
            )
            .set_swift(reference_runtime_version.swift.as_deref().clone())
            .set_symfony(reference_runtime_version.symfony.as_deref().clone())
            .set_tornado(reference_runtime_version.tornado.as_deref().clone())
            .set_unity(reference_runtime_version.unity.as_deref().clone())
            .set_unity_scripting_backend(
                reference_runtime_version
                    .unity_scripting_backend
                    .as_deref()
                    .clone(),
            )
            .set_wordpress(
                reference_runtime_version.wordpress.as_deref().clone(),
            )
            .build();

        assert_eq!(reference_runtime_version_clone, runtime_version);
    }
}
