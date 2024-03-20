use serde::Serialize;

#[cfg_attr(feature = "builders-when-all-public", derive(Default))]
#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct RuntimeVersion {
    pub android_api_level: Option<String>,
    pub bottle: Option<String>,
    pub celery: Option<String>,
    pub clang_version: Option<String>,
    pub cocos2dx: Option<String>,
    pub delayed_job: Option<String>,
    pub django: Option<String>,
    pub dotnet: Option<String>,
    pub dotnet_api_compatibility: Option<String>,
    pub dotnet_clr: Option<String>,
    pub dotnet_scripting_runtime: Option<String>,
    pub electron: Option<String>,
    pub event_machine: Option<String>,
    pub expo_app: Option<String>,
    pub expo_sdk: Option<String>,
    pub flask: Option<String>,
    pub gin: Option<String>,
    pub go: Option<String>,
    pub java_type: Option<String>,
    pub java_version: Option<String>,
    pub jruby: Option<String>,
    pub laravel: Option<String>,
    pub lumen: Option<String>,
    pub magento: Option<String>,
    pub mailman: Option<String>,
    pub martini: Option<String>,
    pub negroni: Option<String>,
    pub node: Option<String>,
    pub os_build: Option<String>,
    pub php: Option<String>,
    pub python: Option<String>,
    pub que: Option<String>,
    pub rack: Option<String>,
    pub rails: Option<String>,
    pub rake: Option<String>,
    pub react_native: Option<String>,
    pub react_native_js_engine: Option<String>,
    pub resque: Option<String>,
    pub revel: Option<String>,
    pub ruby: Option<String>,
    pub shoryoken: Option<String>,
    pub sidekiq: Option<String>,
    pub silex: Option<String>,
    pub sinatra: Option<String>,
    pub spring_boot: Option<String>,
    pub spring_framework: Option<String>,
    pub swift: Option<String>,
    pub symfony: Option<String>,
    pub tornado: Option<String>,
    pub unity: Option<String>,
    pub unity_scripting_backend: Option<String>,
    pub wordpress: Option<String>
}

impl RuntimeVersion {
    pub fn builder() -> RuntimeVersionBuilder {
        RuntimeVersionBuilder {
            runtime_version: RuntimeVersion::default()
        }
    }
}

pub struct RuntimeVersionBuilder {
    runtime_version: RuntimeVersion
}

impl RuntimeVersionBuilder {   
    pub fn set_android_api_level(
        &mut self,
        android_api_level: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.android_api_level = android_api_level.into();

        self
    }
    
    pub fn set_bottle(
        &mut self,
        bottle: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.bottle = bottle.into();

        self
    }
    
    pub fn set_celery(
        &mut self,
        celery: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.celery = celery.into();

        self
    }
    
    pub fn set_clang_version(
        &mut self,
        clang_version: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.clang_version = clang_version.into();

        self
    }
    
    pub fn set_cocos2dx(
        &mut self,
        cocos2dx: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.cocos2dx = cocos2dx.into();

        self
    }
    
    pub fn set_delayed_job(
        &mut self,
        delayed_job: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.delayed_job = delayed_job.into();

        self
    }
    
    pub fn set_django(
        &mut self,
        django: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.django = django.into();

        self
    }
    
    pub fn set_dotnet(
        &mut self,
        dotnet: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.dotnet = dotnet.into();

        self
    }
    
    pub fn set_dotnet_api_compatibility(
        &mut self,
        dotnet_api_compatibility: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.dotnet_api_compatibility
            = dotnet_api_compatibility.into();

        self
    }
    
    pub fn set_dotnet_clr(
        &mut self,
        dotnet_clr: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.dotnet_clr = dotnet_clr.into();

        self
    }
    
    pub fn set_dotnet_scripting_runtime(
        &mut self,
        dotnet_scripting_runtime: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.dotnet_scripting_runtime
            = dotnet_scripting_runtime.into();

        self
    }
    
    pub fn set_electron(
        &mut self,
        electron: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.electron = electron.into();

        self
    }
    
    pub fn set_event_machine(
        &mut self,
        event_machine: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.event_machine = event_machine.into();

        self
    }
    
    pub fn set_expo_app(
        &mut self,
        expo_app: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.expo_app = expo_app.into();

        self
    }
    
    pub fn set_expo_sdk(
        &mut self,
        expo_sdk: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.expo_sdk = expo_sdk.into();

        self
    }
    
    pub fn set_flask(
        &mut self,
        flask: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.flask = flask.into();

        self
    }
    
    pub fn set_gin(&mut self, gin: impl Into<Option<String>>) -> &mut Self {
        self.runtime_version.gin = gin.into();

        self
    }
    
    pub fn set_go(&mut self, go: impl Into<Option<String>>) -> &mut Self {
        self.runtime_version.go = go.into();

        self
    }
    
    pub fn set_java_type(
        &mut self,
        java_type: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.java_type = java_type.into();

        self
    }
    
    pub fn set_java_version(
        &mut self,
        java_version: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.java_version = java_version.into();

        self
    }
    
    pub fn set_jruby(
        &mut self,
        jruby: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.jruby = jruby.into();

        self
    }
    
    pub fn set_laravel(
        &mut self,
        laravel: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.laravel = laravel.into();

        self
    }
    
    pub fn set_lumen(
        &mut self,
        lumen: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.lumen = lumen.into();

        self
    }
    
    pub fn set_magento(
        &mut self,
        magento: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.magento = magento.into();

        self
    }
    
    pub fn set_mailman(
        &mut self,
        mailman: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.mailman = mailman.into();

        self
    }
    
    pub fn set_martini(
        &mut self,
        martini: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.martini = martini.into();

        self
    }
    
    pub fn set_negroni(
        &mut self,
        negroni: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.negroni = negroni.into();

        self
    }
    
    pub fn set_node(
        &mut self,
        node: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.node = node.into();

        self
    }
    
    pub fn set_os_build(
        &mut self,
        os_build: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.os_build = os_build.into();

        self
    }
    
    pub fn set_php(
        &mut self,
        php: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.php = php.into();

        self
    }
    
    pub fn set_python(
        &mut self,
        python: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.python = python.into();

        self
    }
    
    pub fn set_que(
        &mut self,
        que: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.que = que.into();

        self
    }
    
    pub fn set_rack(
        &mut self,
        rack: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.rack = rack.into();

        self
    }
    
    pub fn set_rails(
        &mut self,
        rails: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.rails = rails.into();

        self
    }
    
    pub fn set_rake(
        &mut self,
        rake: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.rake = rake.into();

        self
    }
    
    pub fn set_react_native(
        &mut self,
        react_native: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.react_native = react_native.into();

        self
    }
    
    pub fn set_react_native_js_engine(
        &mut self,
        react_native_js_engine: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.react_native_js_engine
            = react_native_js_engine.into();

        self
    }
    
    pub fn set_resque(
        &mut self,
        resque: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.resque = resque.into();

        self
    }
    
    pub fn set_revel(
        &mut self,
        revel: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.revel = revel.into();

        self
    }
    
    pub fn set_ruby(
        &mut self,
        ruby: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.ruby = ruby.into();

        self
    }
    
    pub fn set_shoryoken(
        &mut self,
        shoryoken: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.shoryoken = shoryoken.into();

        self
    }
    
    pub fn set_sidekiq(
        &mut self,
        sidekiq: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.sidekiq = sidekiq.into();

        self
    }
    
    pub fn set_silex(
        &mut self,
        silex: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.silex = silex.into();

        self
    }
    
    pub fn set_sinatra(
        &mut self,
        sinatra: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.sinatra = sinatra.into();

        self
    }
    
    pub fn set_spring_boot(
        &mut self,
        spring_boot: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.spring_boot = spring_boot.into();

        self
    }
    
    pub fn set_spring_framework(
        &mut self,
        spring_framework: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.spring_framework = spring_framework.into();

        self
    }
    
    pub fn set_swift(
        &mut self,
        swift: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.swift = swift.into();

        self
    }
    
    pub fn set_symfony(
        &mut self,
        symfony: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.symfony = symfony.into();

        self
    }
    
    pub fn set_tornado(
        &mut self,
        tornado: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.tornado = tornado.into();

        self
    }
    
    pub fn set_unity(
        &mut self,
        unity: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.unity = unity.into();

        self
    }
    
    pub fn set_unity_scripting_backend(
        &mut self,
        unity_scripting_backend: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.unity_scripting_backend
            = unity_scripting_backend.into();

        self
    }
    
    pub fn set_wordpress(
        &mut self,
        wordpress: impl Into<Option<String>>
    ) -> &mut Self {
        self.runtime_version.wordpress = wordpress.into();

        self
    }

    pub fn build(&mut self) -> RuntimeVersion {
        self.runtime_version.clone()
    }
}