use serde::Serialize;

#[derive(Clone, Debug, Default, Serialize, Eq, PartialEq)]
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
    pub event_machine: Option<String>,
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

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl RuntimeVersion {
    pub fn builder() -> RuntimeVersionBuilder {
        RuntimeVersionBuilder {
            runtime_version: RuntimeVersion::default()
        }
    }
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
pub struct RuntimeVersionBuilder {
    runtime_version: RuntimeVersion
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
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
        self.runtime_version.dotnet_api_compatibility = 
            dotnet_api_compatibility.into().map(|item| item.into());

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
        self.runtime_version.dotnet_scripting_runtime = 
            dotnet_scripting_runtime.into().map(|item| item.into());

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
            .set_android_api_level(reference_runtime_version.android_api_level.as_deref().clone())
            .set_bottle(reference_runtime_version.bottle.as_deref().clone())
            .set_celery(reference_runtime_version.celery.as_deref().clone())
            .set_clang_version(reference_runtime_version.clang_version.as_deref().clone())
            .set_cocos2dx(reference_runtime_version.cocos2dx.as_deref().clone())
            .set_delayed_job(reference_runtime_version.delayed_job.as_deref().clone())
            .set_django(reference_runtime_version.django.as_deref().clone())
            .set_dotnet(reference_runtime_version.dotnet.as_deref().clone())
            .set_dotnet_api_compatibility(reference_runtime_version.dotnet_api_compatibility.as_deref().clone())
            .set_dotnet_clr(reference_runtime_version.dotnet_clr.as_deref().clone())
            .set_dotnet_scripting_runtime(reference_runtime_version.dotnet_scripting_runtime.as_deref().clone())
            .set_event_machine(reference_runtime_version.event_machine.as_deref().clone())
            .set_flask(reference_runtime_version.flask.as_deref().clone())
            .set_gin(reference_runtime_version.gin.as_deref().clone())
            .set_go(reference_runtime_version.go.as_deref().clone())
            .set_java_type(reference_runtime_version.java_type.as_deref().clone())
            .set_java_version(reference_runtime_version.java_version.as_deref().clone())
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
            .set_react_native(reference_runtime_version.react_native.as_deref().clone())
            .set_react_native_js_engine(reference_runtime_version.react_native_js_engine.as_deref().clone())
            .set_resque(reference_runtime_version.resque.as_deref().clone())
            .set_revel(reference_runtime_version.revel.as_deref().clone())
            .set_ruby(reference_runtime_version.ruby.as_deref().clone())
            .set_shoryoken(reference_runtime_version.shoryoken.as_deref().clone())
            .set_sidekiq(reference_runtime_version.sidekiq.as_deref().clone())
            .set_silex(reference_runtime_version.silex.as_deref().clone())
            .set_sinatra(reference_runtime_version.sinatra.as_deref().clone())
            .set_spring_boot(reference_runtime_version.spring_boot.as_deref().clone())
            .set_spring_framework(reference_runtime_version.spring_framework.as_deref().clone())
            .set_swift(reference_runtime_version.swift.as_deref().clone())
            .set_symfony(reference_runtime_version.symfony.as_deref().clone())
            .set_tornado(reference_runtime_version.tornado.as_deref().clone())
            .set_unity(reference_runtime_version.unity.as_deref().clone())
            .set_unity_scripting_backend(reference_runtime_version.unity_scripting_backend.as_deref().clone())
            .set_wordpress(reference_runtime_version.wordpress.as_deref().clone())
            .build();

        assert_eq!(reference_runtime_version_clone, runtime_version);
    }
}