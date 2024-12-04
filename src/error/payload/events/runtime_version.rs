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