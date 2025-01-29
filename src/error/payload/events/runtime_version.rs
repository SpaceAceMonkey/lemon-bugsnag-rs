use serde::Serialize;

/// Used to track information about various runtimes that your
/// program may be using.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
/// 
/// let rt = RuntimeVersion {
///     celery: Some("2.4.6".to_string()),
///     django: Some("8.0.2".to_string()),
///     // Configure other fields as necessary
///     // ...
///     ..RuntimeVersion::default()
/// };
/// ```
#[cfg_attr(feature = "optional-builders", derive(Default))]
#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeVersion {
    /// Andoid API level. Android only.
    pub android_api_level: Option<String>,
    /// Bottle framework version. Python only.
    pub bottle: Option<String>,
    /// Celery task queue version. Python only.
    pub celery: Option<String>,
    /// Clang compiler version. iOS/tvOS/macOS only.
    pub clang_version: Option<String>,
    /// Cocos2d-x framework version. Cocos2d-x only.
    pub cocos2dx: Option<String>,
    /// Delayed Job framework version. Ruby only.
    pub delayed_job: Option<String>,
    /// Django framework version. Python only.
    pub django: Option<String>,
    /// Description of the framework. .NET only.
    pub dotnet: Option<String>,
    /// .NET API compatibility level. Unity only.
    pub dotnet_api_compatibility: Option<String>,
    /// Version of .NET Common Language Runtime. .NET only.
    pub dotnet_clr: Option<String>,
    /// .NET scripting runtime version. Unity only.
    pub dotnet_scripting_runtime: Option<String>,
    /// Electron platform version. Electron only.
    pub electron: Option<String>,
    /// EventMachine library version. Ruby only.
    pub event_machine: Option<String>,
    /// Expo app version. Expo only.
    pub expo_app: Option<String>,
    /// Expo SDK version. Expo only.
    pub expo_sdk: Option<String>,
    /// Flask framework version. Python only.
    pub flask: Option<String>,
    /// Gin framework version. Go only.
    pub gin: Option<String>,
    /// Go language version. Go only.
    pub go: Option<String>,
    /// Java platform implementation type. Java only.
    pub java_type: Option<String>,
    /// Java runtime version. Java only.
    pub java_version: Option<String>,
    /// Version of JRuby. Ruby only.
    pub jruby: Option<String>,
    /// Laravel framework version. PHP only.
    pub laravel: Option<String>,
    /// Lumen framework version. PHP only.
    pub lumen: Option<String>,
    /// Magento platform version. PHP only.
    pub magento: Option<String>,
    /// Mailman framework version. Ruby only.
    pub mailman: Option<String>,
    /// Martini framework version. Go only.
    pub martini: Option<String>,
    /// Negroni framework version. Go only.
    pub negroni: Option<String>,
    /// Node.js version. Javascript only.
    pub node: Option<String>,
    /// Build number of the OS. iOS/tvOS/macOS only.
    pub os_build: Option<String>,
    /// Version of PHP. PHP only.
    pub php: Option<String>,
    /// Version of Python. Python only.
    pub python: Option<String>,
    /// Que job queue version. Ruby only.
    pub que: Option<String>,
    /// Rack webserver version. Ruby only.
    pub rack: Option<String>,
    /// Ruby on Rails version. Ruby only.
    pub rails: Option<String>,
    /// Rake tool version. Ruby only.
    pub rake: Option<String>,
    /// Version of React Native. React Native/Expo only.
    pub react_native: Option<String>,
    /// Javascript engine type. React Native/Expo only.
    pub react_native_js_engine: Option<String>,
    /// Resque library version. Ruby only.
    pub resque: Option<String>,
    /// Revel framework version. Go only.
    pub revel: Option<String>,
    /// Version of Ruby. Ruby only.
    pub ruby: Option<String>,
    /// Shoryoken framework version. Ruby only.
    pub shoryoken: Option<String>,
    /// Sidekiq scheduler version. Ruby only.
    pub sidekiq: Option<String>,
    /// Silex framework version. PHP only.
    pub silex: Option<String>,
    /// Sinatra DSL version. Ruby only.
    pub sinatra: Option<String>,
    /// Spring Boot framework version. Java only.
    pub spring_boot: Option<String>,
    /// Spring framework version. Java only.
    pub spring_framework: Option<String>,
    /// Swift language version. iOS/tvOS/macOS only.
    pub swift: Option<String>,
    /// Symfony framework version. PHP only.
    pub symfony: Option<String>,
    /// Tornado framework version. Python only.
    pub tornado: Option<String>,
    /// Version of Unity.
    pub unity: Option<String>,
    /// The Unity scripting backend - Mono or IL2CPP. Unity only.
    pub unity_scripting_backend: Option<String>,
    /// Wordpress version. PHP only.
    pub wordpress: Option<String>
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl RuntimeVersion {
    /// Retrieve a builer for creating [RuntimeVersion] structs.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// ```
    pub fn builder() -> RuntimeVersionBuilder {
        RuntimeVersionBuilder {
            runtime_version: RuntimeVersion::default()
        }
    }
}

/// Builder used to generate [RuntimeVersion] stucts.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
/// 
/// let mut rb = RuntimeVersion::builder();
/// // Configure builder to suit your needs.
/// // ...
/// let rv = rb.build();
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
pub struct RuntimeVersionBuilder {
    runtime_version: RuntimeVersion
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl RuntimeVersionBuilder {   
    /// Sets the [Android API level](RuntimeVersion::android_api_level).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_android_api_level("Version goes here");
    /// ```
    pub fn set_android_api_level<'a>(
        &mut self,
        android_api_level: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.android_api_level = 
            android_api_level.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Bottle framework version](RuntimeVersion::bottle).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_bottle("Version goes here");
    /// ```
    pub fn set_bottle<'a>(
        &mut self,
        bottle: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.bottle = bottle.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Celery version](RuntimeVersion::celery).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_celery("Version goes here");
    /// ```
    pub fn set_celery<'a>(
        &mut self,
        celery: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.celery = celery.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Clang version](RuntimeVersion::clang_version).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_clang_version("Version goes here");
    /// ```
    pub fn set_clang_version<'a>(
        &mut self,
        clang_version: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.clang_version = 
            clang_version.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Cocos2dx framework version](RuntimeVersion::cocos2dx).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_cocos2dx("Version goes here");
    /// ```
    pub fn set_cocos2dx<'a>(
        &mut self,
        cocos2dx: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.cocos2dx = 
            cocos2dx.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Delayed Job framework version](RuntimeVersion::delayed_job).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_delayed_job("Version goes here");
    /// ```
    pub fn set_delayed_job<'a>(
        &mut self,
        delayed_job: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.delayed_job = 
            delayed_job.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Django framework version](RuntimeVersion::django).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_django("Version goes here");
    /// ```
    pub fn set_django<'a>(
        &mut self,
        django: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.django = django.into().map(|item| item.into());

        self
    }
    
    /// Sets the [.NET framework description](RuntimeVersion::dotnet).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_dotnet(".NET Framework 9.0.0");
    /// ```
    pub fn set_dotnet<'a>(
        &mut self,
        dotnet: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.dotnet = dotnet.into().map(|item| item.into());

        self
    }
    
    /// Sets the [.NET API compatability level](RuntimeVersion::dotnet_api_compatibility).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_android_api_level("Version goes here");
    /// ```
    pub fn set_dotnet_api_compatibility<'a>(
        &mut self,
        dotnet_api_compatibility: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.dotnet_api_compatibility
            = dotnet_api_compatibility.into().map(|item| item.into());

        self
    }
    
    /// Sets the [.NET CLR level](RuntimeVersion::dotnet_clr).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_dotnet_clr("Version goes here");
    /// ```
    pub fn set_dotnet_clr<'a>(
        &mut self,
        dotnet_clr: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.dotnet_clr = 
            dotnet_clr.into().map(|item| item.into());

        self
    }
    
    /// Sets the [.NET scripting runtime version](RuntimeVersion::dotnet_scripting_runtime).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_dotnet_scripting_runtime("Version goes here");
    /// ```
    pub fn set_dotnet_scripting_runtime<'a>(
        &mut self,
        dotnet_scripting_runtime: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.dotnet_scripting_runtime
            = dotnet_scripting_runtime.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Electron version](RuntimeVersion::electron).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_electron("Version goes here");
    /// ```
    pub fn set_electron<'a>(
        &mut self,
        electron: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.electron = 
            electron.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Event Machine version](RuntimeVersion::event_machine).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_android_api_level("Version goes here");
    /// ```
    pub fn set_event_machine<'a>(
        &mut self,
        event_machine: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.event_machine = 
            event_machine.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Expo app version](RuntimeVersion::expo_app).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_expo_app("Version goes here");
    /// ```
    pub fn set_expo_app<'a>(
        &mut self,
        expo_app: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.expo_app = 
            expo_app.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Expo SDK version](RuntimeVersion::expo_sdk).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_expo_sdk("Version goes here");
    /// ```
    pub fn set_expo_sdk<'a>(
        &mut self,
        expo_sdk: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.expo_sdk = 
            expo_sdk.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Flask framework version](RuntimeVersion::flask).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_flask("Version goes here");
    /// ```
    pub fn set_flask<'a>(
        &mut self,
        flask: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.flask = flask.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Gin framework version](RuntimeVersion::gin).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_gin("Version goes here");
    /// ```
    pub fn set_gin<'a>(
        &mut self, 
        gin: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.gin = gin.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Go language version](RuntimeVersion::go).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_go("Version goes here");
    /// ```
    pub fn set_go<'a>(
        &mut self, 
        go: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.go = go.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Java platform implementation type](RuntimeVersion::java_type).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_java_type("Java(TM) SE Runtime Environment");
    /// ```
    pub fn set_java_type<'a>(
        &mut self,
        java_type: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.java_type = 
            java_type.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Jaa version](RuntimeVersion::java_version).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_java_version("Version goes here");
    /// ```
    pub fn set_java_version<'a>(
        &mut self,
        java_version: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.java_version = 
            java_version.into().map(|item| item.into());

        self
    }
    
    /// Sets the [JRuby version](RuntimeVersion::jruby).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_jruby("Version goes here");
    /// ```
    pub fn set_jruby<'a>(
        &mut self,
        jruby: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.jruby = jruby.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Laravel framework version](RuntimeVersion::laravel).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_laravel("Version goes here");
    /// ```
    pub fn set_laravel<'a>(
        &mut self,
        laravel: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.laravel = laravel.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Lumen framework version](RuntimeVersion::lumen).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_lumen("Version goes here");
    /// ```
    pub fn set_lumen<'a>(
        &mut self,
        lumen: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.lumen = lumen.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Magento platform version](RuntimeVersion::magento).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_magento("Version goes here");
    /// ```
    pub fn set_magento<'a>(
        &mut self,
        magento: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.magento = magento.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Mailman framework version](RuntimeVersion::mailman).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_mailman("Version goes here");
    /// ```
    pub fn set_mailman<'a>(
        &mut self,
        mailman: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.mailman = mailman.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Martini framework version](RuntimeVersion::martini).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_martini("Version goes here");
    /// ```
    pub fn set_martini<'a>(
        &mut self,
        martini: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.martini = martini.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Negroni framework version](RuntimeVersion::negroni).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_negroni("Version goes here");
    /// ```
    pub fn set_negroni<'a>(
        &mut self,
        negroni: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.negroni = negroni.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Node runtime version](RuntimeVersion::node).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_node("Version goes here");
    /// ```
    pub fn set_node<'a>(
        &mut self,
        node: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.node = node.into().map(|item| item.into());

        self
    }
    
    /// Sets the [iOS build number](RuntimeVersion::os_build).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_os_build("Version goes here");
    /// ```
    pub fn set_os_build<'a>(
        &mut self,
        os_build: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.os_build = 
            os_build.into().map(|item| item.into());

        self
    }
    
    /// Sets the [PHP version](RuntimeVersion::php).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_php("Version goes here");
    /// ```
    pub fn set_php<'a>(
        &mut self,
        php: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.php = php.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Python version](RuntimeVersion::python).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_python("Version goes here");
    /// ```
    pub fn set_python<'a>(
        &mut self,
        python: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.python = python.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Que job version](RuntimeVersion::que).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_que("Version goes here");
    /// ```
    pub fn set_que<'a>(
        &mut self,
        que: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.que = que.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Rack webserver version](RuntimeVersion::rack).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_rack("Version goes here");
    /// ```
    pub fn set_rack<'a>(
        &mut self,
        rack: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.rack = rack.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Ruby on Rails version](RuntimeVersion::rails).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_rails("Version goes here");
    /// ```
    pub fn set_rails<'a>(
        &mut self,
        rails: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.rails = rails.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Rake tool version](RuntimeVersion::rake).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_rake("Version goes here");
    /// ```
    pub fn set_rake<'a>(
        &mut self,
        rake: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.rake = rake.into().map(|item| item.into());

        self
    }
    
    /// Sets the [React Native version](RuntimeVersion::react_native).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_react_native("Version goes here");
    /// ```
    pub fn set_react_native<'a>(
        &mut self,
        react_native: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.react_native = 
            react_native.into().map(|item| item.into());

        self
    }
    
    /// Sets the [React Native Javscript Engine Version](RuntimeVersion::react_native_js_engine).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_react_native_js_engine("Version goes here");
    /// ```
    pub fn set_react_native_js_engine<'a>(
        &mut self,
        react_native_js_engine: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.react_native_js_engine
            = react_native_js_engine.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Resque library version](RuntimeVersion::resque).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_resque("Version goes here");
    /// ```
    pub fn set_resque<'a>(
        &mut self,
        resque: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.resque = resque.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Revel framework version](RuntimeVersion::revel).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_revel("Version goes here");
    /// ```
    pub fn set_revel<'a>(
        &mut self,
        revel: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.revel = revel.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Ruby runtime version](RuntimeVersion::ruby).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_ruby("Version goes here");
    /// ```
    pub fn set_ruby<'a>(
        &mut self,
        ruby: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.ruby = ruby.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Shoryoken framework version](RuntimeVersion::shoryoken).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_shoryoken("Version goes here");
    /// ```
    pub fn set_shoryoken<'a>(
        &mut self,
        shoryoken: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.shoryoken = 
            shoryoken.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Sidekiq scheduler version](RuntimeVersion::sidekiq).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_sidekiq("Version goes here");
    /// ```
    pub fn set_sidekiq<'a>(
        &mut self,
        sidekiq: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.sidekiq = sidekiq.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Silex framework version](RuntimeVersion::silex).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_silex("Version goes here");
    /// ```
    pub fn set_silex<'a>(
        &mut self,
        silex: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.silex = silex.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Sinatra framework version](RuntimeVersion::sinatra).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_sinatra("Version goes here");
    /// ```
    pub fn set_sinatra<'a>(
        &mut self,
        sinatra: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.sinatra = sinatra.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Spring Boot framework version](RuntimeVersion::spring_boot).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_spring_boot("Version goes here");
    /// ```
    pub fn set_spring_boot<'a>(
        &mut self,
        spring_boot: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.spring_boot = 
            spring_boot.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Spring framework version](RuntimeVersion::spring_framework).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_spring_framework("Version goes here");
    /// ```
    pub fn set_spring_framework<'a>(
        &mut self,
        spring_framework: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.spring_framework = 
            spring_framework.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Swift language version](RuntimeVersion::swift).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_swift("Version goes here");
    /// ```
    pub fn set_swift<'a>(
        &mut self,
        swift: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.swift = swift.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Symfony framework version](RuntimeVersion::symfony).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_symfony("Version goes here");
    /// ```
    pub fn set_symfony<'a>(
        &mut self,
        symfony: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.symfony = symfony.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Tornado framework version](RuntimeVersion::tornado).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_tornado("Version goes here");
    /// ```
    pub fn set_tornado<'a>(
        &mut self,
        tornado: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.tornado = tornado.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Unity version](RuntimeVersion::unity).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_unity("Version goes here");
    /// ```
    pub fn set_unity<'a>(
        &mut self,
        unity: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.unity = unity.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Unity scripting backend](RuntimeVersion::unity_scripting_backend).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_unity_scripting_backend("Version goes here");
    /// ```
    pub fn set_unity_scripting_backend<'a>(
        &mut self,
        unity_scripting_backend: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.unity_scripting_backend
            = unity_scripting_backend.into().map(|item| item.into());

        self
    }
    
    /// Sets the [Wordpress version](RuntimeVersion::wordpress).
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_wordpress("Version goes here");
    /// ```
    pub fn set_wordpress<'a>(
        &mut self,
        wordpress: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.wordpress = 
            wordpress.into().map(|item| item.into());

        self
    }

    /// Generates a [RuntimeVersion] struct from the builder.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::runtime_version::RuntimeVersion;
    /// 
    /// let mut rb = RuntimeVersion::builder();
    /// rb.set_unity("6.x.y").set_unity_scripting_backend("Mono");
    /// 
    /// let runtime_version = rb.build();
    /// 
    /// # assert_eq!(runtime_version.unity.unwrap(), "6.x.y".to_string());
    /// # assert_eq!(runtime_version.unity_scripting_backend.unwrap(), "Mono".to_string());
    /// ```
    pub fn build(&self) -> RuntimeVersion {
        self.runtime_version.clone()
    }
}

#[cfg(test)]
mod test {
    #[cfg(feature = "optional-builders")]
    #[test]
    pub fn test_error_payload_events_runtime_version_builder() {
        use crate::error::payload::events::runtime_version::RuntimeVersion;

        let test_runtime_version = RuntimeVersion {
            android_api_level: "android_api_level".to_string().into(),
            bottle: "bottle".to_string().into(),
            celery: "Celery".to_string().into(),
            clang_version: "clang_version".to_string().into(),
            cocos2dx: "cocos2dx".to_string().into(),
            delayed_job: "delayed_job".to_string().into(),
            django: "django".to_string().into(),
            dotnet: "dotnet".to_string().into(),
            dotnet_api_compatibility: "dotnet_api_compatability".to_string().into(),
            dotnet_clr: "dotnet_clr".to_string().into(),
            dotnet_scripting_runtime: "dotnet_scripting_runtime".to_string().into(),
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
            react_native_js_engine: "react_native_js_engine".to_string().into(),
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
            unity_scripting_backend: "unity_scripting_backend".to_string().into(),
            wordpress: "wordpress".to_string().into(),
        };

        let runtime_version = RuntimeVersion::builder()
            .set_android_api_level(
                test_runtime_version.android_api_level.as_deref()
            )
            .set_bottle(test_runtime_version.bottle.as_deref())
            .set_celery(test_runtime_version.celery.as_deref())
            .set_clang_version(test_runtime_version.clang_version.as_deref())
            .set_cocos2dx(test_runtime_version.cocos2dx.as_deref())
            .set_delayed_job(test_runtime_version.delayed_job.as_deref())
            .set_django(test_runtime_version.django.as_deref())
            .set_dotnet(test_runtime_version.dotnet.as_deref())
            .set_dotnet_api_compatibility(
                test_runtime_version.dotnet_api_compatibility.as_deref()
            )
            .set_dotnet_clr(
                test_runtime_version.dotnet_clr.as_deref()
            )
            .set_dotnet_scripting_runtime(
                test_runtime_version.dotnet_scripting_runtime.as_deref()
            )
            .set_electron(test_runtime_version.electron.as_deref())
            .set_event_machine(test_runtime_version.event_machine.as_deref())
            .set_expo_app(test_runtime_version.expo_app.as_deref())
            .set_expo_sdk(test_runtime_version.expo_sdk.as_deref())
            .set_flask(test_runtime_version.flask.as_deref())
            .set_gin(test_runtime_version.gin.as_deref())
            .set_go(test_runtime_version.go.as_deref())
            .set_java_type(test_runtime_version.java_type.as_deref())
            .set_java_version(test_runtime_version.java_version.as_deref())
            .set_jruby(test_runtime_version.jruby.as_deref())
            .set_laravel(test_runtime_version.laravel.as_deref())
            .set_lumen(test_runtime_version.lumen.as_deref())
            .set_magento(test_runtime_version.magento.as_deref())
            .set_mailman(test_runtime_version.mailman.as_deref())
            .set_martini(test_runtime_version.martini.as_deref())
            .set_negroni(test_runtime_version.negroni.as_deref())
            .set_node(test_runtime_version.node.as_deref())
            .set_os_build(test_runtime_version.os_build.as_deref())
            .set_php(test_runtime_version.php.as_deref())
            .set_python(test_runtime_version.python.as_deref())
            .set_que(test_runtime_version.que.as_deref())
            .set_rack(test_runtime_version.rack.as_deref())
            .set_rails(test_runtime_version.rails.as_deref())
            .set_rake(test_runtime_version.rake.as_deref())
            .set_react_native(test_runtime_version.react_native.as_deref())
            .set_react_native_js_engine(
                test_runtime_version.react_native_js_engine.as_deref()
            )
            .set_resque(test_runtime_version.resque.as_deref())
            .set_revel(test_runtime_version.revel.as_deref())
            .set_ruby(test_runtime_version.ruby.as_deref())
            .set_shoryoken(test_runtime_version.shoryoken.as_deref())
            .set_sidekiq(test_runtime_version.sidekiq.as_deref())
            .set_silex(test_runtime_version.silex.as_deref())
            .set_sinatra(test_runtime_version.sinatra.as_deref())
            .set_spring_boot(test_runtime_version.spring_boot.as_deref())
            .set_spring_framework(test_runtime_version.spring_framework.as_deref())
            .set_swift(test_runtime_version.swift.as_deref())
            .set_symfony(test_runtime_version.symfony.as_deref())
            .set_tornado(test_runtime_version.tornado.as_deref())
            .set_unity(test_runtime_version.unity.as_deref())
            .set_unity_scripting_backend(
                test_runtime_version.unity_scripting_backend.as_deref()
            )
            .set_wordpress(test_runtime_version.wordpress.as_deref())
            .build();

        assert_eq!(runtime_version, test_runtime_version);
    }
}