use serde::Serialize;

#[cfg_attr(feature = "optional-builders", derive(Default))]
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

#[cfg(feature = "optional-builders")]
impl RuntimeVersion {
    pub fn builder() -> RuntimeVersionBuilder {
        RuntimeVersionBuilder {
            runtime_version: RuntimeVersion::default()
        }
    }
}

#[cfg(feature = "optional-builders")]
pub struct RuntimeVersionBuilder {
    runtime_version: RuntimeVersion
}

#[cfg(feature = "optional-builders")]
impl RuntimeVersionBuilder {   
    pub fn set_android_api_level<'a>(
        &mut self,
        android_api_level: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.android_api_level = 
            android_api_level.into().map(|item| item.into());

        self
    }
    
    pub fn set_bottle<'a>(
        &mut self,
        bottle: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.bottle = bottle.into().map(|item| item.into());

        self
    }
    
    pub fn set_celery<'a>(
        &mut self,
        celery: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.celery = celery.into().map(|item| item.into());

        self
    }
    
    pub fn set_clang_version<'a>(
        &mut self,
        clang_version: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.clang_version = 
            clang_version.into().map(|item| item.into());

        self
    }
    
    pub fn set_cocos2dx<'a>(
        &mut self,
        cocos2dx: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.cocos2dx = 
            cocos2dx.into().map(|item| item.into());

        self
    }
    
    pub fn set_delayed_job<'a>(
        &mut self,
        delayed_job: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.delayed_job = 
            delayed_job.into().map(|item| item.into());

        self
    }
    
    pub fn set_django<'a>(
        &mut self,
        django: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.django = django.into().map(|item| item.into());

        self
    }
    
    pub fn set_dotnet<'a>(
        &mut self,
        dotnet: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.dotnet = dotnet.into().map(|item| item.into());

        self
    }
    
    pub fn set_dotnet_api_compatibility<'a>(
        &mut self,
        dotnet_api_compatibility: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.dotnet_api_compatibility
            = dotnet_api_compatibility.into().map(|item| item.into());

        self
    }
    
    pub fn set_dotnet_clr<'a>(
        &mut self,
        dotnet_clr: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.dotnet_clr = 
            dotnet_clr.into().map(|item| item.into());

        self
    }
    
    pub fn set_dotnet_scripting_runtime<'a>(
        &mut self,
        dotnet_scripting_runtime: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.dotnet_scripting_runtime
            = dotnet_scripting_runtime.into().map(|item| item.into());

        self
    }
    
    pub fn set_electron<'a>(
        &mut self,
        electron: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.electron = 
            electron.into().map(|item| item.into());

        self
    }
    
    pub fn set_event_machine<'a>(
        &mut self,
        event_machine: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.event_machine = 
            event_machine.into().map(|item| item.into());

        self
    }
    
    pub fn set_expo_app<'a>(
        &mut self,
        expo_app: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.expo_app = 
            expo_app.into().map(|item| item.into());

        self
    }
    
    pub fn set_expo_sdk<'a>(
        &mut self,
        expo_sdk: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.expo_sdk = 
            expo_sdk.into().map(|item| item.into());

        self
    }
    
    pub fn set_flask<'a>(
        &mut self,
        flask: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.flask = flask.into().map(|item| item.into());

        self
    }
    
    pub fn set_gin<'a>(
        &mut self, 
        gin: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.gin = gin.into().map(|item| item.into());

        self
    }
    
    pub fn set_go<'a>(
        &mut self, 
        go: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.go = go.into().map(|item| item.into());

        self
    }
    
    pub fn set_java_type<'a>(
        &mut self,
        java_type: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.java_type = 
            java_type.into().map(|item| item.into());

        self
    }
    
    pub fn set_java_version<'a>(
        &mut self,
        java_version: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.java_version = 
            java_version.into().map(|item| item.into());

        self
    }
    
    pub fn set_jruby<'a>(
        &mut self,
        jruby: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.jruby = jruby.into().map(|item| item.into());

        self
    }
    
    pub fn set_laravel<'a>(
        &mut self,
        laravel: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.laravel = laravel.into().map(|item| item.into());

        self
    }
    
    pub fn set_lumen<'a>(
        &mut self,
        lumen: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.lumen = lumen.into().map(|item| item.into());

        self
    }
    
    pub fn set_magento<'a>(
        &mut self,
        magento: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.magento = magento.into().map(|item| item.into());

        self
    }
    
    pub fn set_mailman<'a>(
        &mut self,
        mailman: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.mailman = mailman.into().map(|item| item.into());

        self
    }
    
    pub fn set_martini<'a>(
        &mut self,
        martini: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.martini = martini.into().map(|item| item.into());

        self
    }
    
    pub fn set_negroni<'a>(
        &mut self,
        negroni: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.negroni = negroni.into().map(|item| item.into());

        self
    }
    
    pub fn set_node<'a>(
        &mut self,
        node: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.node = node.into().map(|item| item.into());

        self
    }
    
    pub fn set_os_build<'a>(
        &mut self,
        os_build: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.os_build = 
            os_build.into().map(|item| item.into());

        self
    }
    
    pub fn set_php<'a>(
        &mut self,
        php: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.php = php.into().map(|item| item.into());

        self
    }
    
    pub fn set_python<'a>(
        &mut self,
        python: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.python = python.into().map(|item| item.into());

        self
    }
    
    pub fn set_que<'a>(
        &mut self,
        que: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.que = que.into().map(|item| item.into());

        self
    }
    
    pub fn set_rack<'a>(
        &mut self,
        rack: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.rack = rack.into().map(|item| item.into());

        self
    }
    
    pub fn set_rails<'a>(
        &mut self,
        rails: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.rails = rails.into().map(|item| item.into());

        self
    }
    
    pub fn set_rake<'a>(
        &mut self,
        rake: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.rake = rake.into().map(|item| item.into());

        self
    }
    
    pub fn set_react_native<'a>(
        &mut self,
        react_native: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.react_native = 
            react_native.into().map(|item| item.into());

        self
    }
    
    pub fn set_react_native_js_engine<'a>(
        &mut self,
        react_native_js_engine: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.react_native_js_engine
            = react_native_js_engine.into().map(|item| item.into());

        self
    }
    
    pub fn set_resque<'a>(
        &mut self,
        resque: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.resque = resque.into().map(|item| item.into());

        self
    }
    
    pub fn set_revel<'a>(
        &mut self,
        revel: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.revel = revel.into().map(|item| item.into());

        self
    }
    
    pub fn set_ruby<'a>(
        &mut self,
        ruby: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.ruby = ruby.into().map(|item| item.into());

        self
    }
    
    pub fn set_shoryoken<'a>(
        &mut self,
        shoryoken: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.shoryoken = 
            shoryoken.into().map(|item| item.into());

        self
    }
    
    pub fn set_sidekiq<'a>(
        &mut self,
        sidekiq: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.sidekiq = sidekiq.into().map(|item| item.into());

        self
    }
    
    pub fn set_silex<'a>(
        &mut self,
        silex: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.silex = silex.into().map(|item| item.into());

        self
    }
    
    pub fn set_sinatra<'a>(
        &mut self,
        sinatra: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.sinatra = sinatra.into().map(|item| item.into());

        self
    }
    
    pub fn set_spring_boot<'a>(
        &mut self,
        spring_boot: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.spring_boot = 
            spring_boot.into().map(|item| item.into());

        self
    }
    
    pub fn set_spring_framework<'a>(
        &mut self,
        spring_framework: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.spring_framework = 
            spring_framework.into().map(|item| item.into());

        self
    }
    
    pub fn set_swift<'a>(
        &mut self,
        swift: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.swift = swift.into().map(|item| item.into());

        self
    }
    
    pub fn set_symfony<'a>(
        &mut self,
        symfony: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.symfony = symfony.into().map(|item| item.into());

        self
    }
    
    pub fn set_tornado<'a>(
        &mut self,
        tornado: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.tornado = tornado.into().map(|item| item.into());

        self
    }
    
    pub fn set_unity<'a>(
        &mut self,
        unity: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.unity = unity.into().map(|item| item.into());

        self
    }
    
    pub fn set_unity_scripting_backend<'a>(
        &mut self,
        unity_scripting_backend: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.unity_scripting_backend
            = unity_scripting_backend.into().map(|item| item.into());

        self
    }
    
    pub fn set_wordpress<'a>(
        &mut self,
        wordpress: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.runtime_version.wordpress = 
            wordpress.into().map(|item| item.into());

        self
    }

    pub fn build(&self) -> RuntimeVersion {
        self.runtime_version.clone()
    }
}