use std::collections::HashMap;

use serde::Serialize;

use crate::common::builder::error::BuilderError;

use super::{app::App, breadcrumb::Breadcrumb, device::Device, enums::severity::Severity, exception::Exception, feature_flag::FeatureFlag, request::Request, session::Session, severity_reason::SeverityReason, thread::Thread, user::User };

#[derive(Debug, Default, Clone, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    pub app: Option<App>,
    pub breadcrumbs: Option<Vec<Breadcrumb>>,
    pub context: Option<String>,
    pub device: Option<Device>,
    pub exceptions: Vec<Exception>,
    pub feature_flags: Option<Vec<FeatureFlag>>,
    pub grouping_hash: Option<String>,
    pub meta_data: Option<HashMap<String, String>>,
    pub project_packages: Option<Vec<String>>,
    pub request: Option<Request>,
    pub session: Option<Session>,
    pub severity: Option<Severity>,
    pub severity_reason: Option<SeverityReason>,
    pub threads: Option<Vec<Thread>>,
    pub unhandled: Option<bool>,
    pub user: Option<User>,
}

#[cfg(feature = "optional-builders")]
impl Event {
    pub fn builder() -> EventBuilder {
        EventBuilder::default()
    }
}

#[cfg(feature = "optional-builders")]
#[derive(Default)]
pub struct EventBuilder {
    error_event: Event,
    exceptions: Option<Vec<Exception>>
}

#[cfg(feature = "optional-builders")]
impl EventBuilder {
    pub fn set_exceptions(
        &mut self,
        exceptions: impl Into<Vec<Exception>>
    ) -> &mut Self {
        self.exceptions = Some(exceptions.into());

        self
    }

    pub fn set_breadcrumbs(
        &mut self,
        breadcrumbs: impl Into<Option<Vec<Breadcrumb>>>
    ) -> &mut Self {
        self.error_event.breadcrumbs = breadcrumbs.into();

        self
    }

    pub fn set_request(
        &mut self,
        request: impl Into<Option<Request>>
    ) -> &mut Self {
        self.error_event.request = request.into();

        self
    }

    pub fn set_threads(
        &mut self,
        threads: impl Into<Option<Vec<Thread>>>
    ) -> &mut Self {
        self.error_event.threads = threads.into();

        self
    }

    pub fn set_context<'a>(
        &mut self,
        context: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.error_event.context = context.into().map(|item| item.into());

        self
    }

    pub fn set_grouping_hash<'a>(
        &mut self,
        grouping_hash: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.error_event.grouping_hash = grouping_hash.into().map(|item| item.into());

        self
    }

    pub fn set_unhandled(
        &mut self,
        unhandled: impl Into<Option<bool>>
    ) -> &mut Self {
        self.error_event.unhandled = unhandled.into();
        
        self
    }

    pub fn set_severity(
        &mut self,
        severity: impl Into<Option<Severity>>
    ) -> &mut Self {
        self.error_event.severity = severity.into();

        self
    }

    pub fn set_severity_reason(
        &mut self,
        severity_reason: impl Into<Option<SeverityReason>>
    ) -> &mut Self {
        self.error_event.severity_reason = severity_reason.into();

        self
    }

    pub fn set_project_packages<'a>(
        &mut self,
        project_packages: impl Into<Option<Vec<&'a str>>>
    ) -> &mut Self {
        self.error_event.project_packages = project_packages.into().map(
            |vec| vec.into_iter().map(|item| item.into()).collect()
        );

        self
    }

    pub fn set_user(
        &mut self,
        user: impl Into<Option<User>>
    ) -> &mut Self {
        self.error_event.user = user.into();

        self
    }

    pub fn set_app(
        &mut self,
        app: impl Into<Option<App>>
    ) -> &mut Self {
        self.error_event.app = app.into();

        self
    }

    pub fn set_device(
        &mut self,
        device: impl Into<Option<Device>>
    ) -> &mut Self {
        self.error_event.device = device.into();

        self
    }

    pub fn set_session(
        &mut self,
        session: impl Into<Option<Session>>
    ) -> &mut Self {
        self.error_event.session = session.into();

        self
    }

    pub fn set_feature_flags(
        &mut self,
        feature_flags: impl Into<Option<Vec<FeatureFlag>>>
    ) -> &mut Self {
        self.error_event.feature_flags = feature_flags.into();

        self
    }

    pub fn set_meta_data<'a>(
        &mut self,
        meta_data: impl Into<Option<HashMap<&'a str, &'a str>>>
    ) -> &mut Self {
        self.error_event.meta_data = 
        meta_data
            .into()
            .map(|item| {
                item
                    .into_iter()
                    .map(|(key, value)| {
                        (key.into(), value.into())
                    })
                    .collect()
            });

        self
    }

    pub fn build(&mut self) -> Result<Event, BuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.exceptions.is_none() {
            missing_fields.push("exceptions".to_string());
        }

        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField {
                context: "EventBuilder".to_string(),
                fields: missing_fields
            })
        } else {
            self.error_event.exceptions = self.exceptions.clone().unwrap();

            Ok(self.error_event.clone())
        }
    }
}

#[cfg(feature = "convenience-intos")]
impl Into<Vec<Event>> for Event {
    fn into(self) -> Vec<Event> {
        [self].to_vec()
    }
}

#[cfg(feature = "convenience-intos")]
impl Into<Option<Vec<Event>>> for Event {
    fn into(self) -> Option<Vec<Event>> {
        Some([self].into())
    }
}




#[cfg(test)]
mod test {
    /// There is debate about whether or not it is worthwhile to write tests
    /// for getters and setters, but we found it helpful during development
    /// considering just how many getters and setters we were dealing with.
    /// Because the Event struct requires so many sub-structs to be built
    /// before it can itself be created, these tests test the getters and
    /// setters for those sub-structs as well as for the Event struct
    /// itself. Therefore, those individual structs do not have additional
    /// getter and setter tests in their files.s
    mod error_event {
        use std::collections::HashMap;
        use crate::error::payload::events::{app::App, breadcrumb::Breadcrumb, device::Device, enums::{binary_arch::BinaryArch, breadcrumb_type::BreadcrumbType, runtime_type::RuntimeType, severity::Severity, severity_reason_type::SeverityReasonType}, exception::Exception, feature_flag::FeatureFlag, request::Request, runtime_version::RuntimeVersion, session::Session, severity_reason::SeverityReason, severity_reason_attribute::SeverityReasonAttribute, stack_trace::StackTrace, stack_trace_code::StackTraceCode, thread::Thread, user::User};
    
        use crate::test::test_utility::{extract_event_at_index, get_error_client_builder, get_event_builder};
        use chrono::Timelike;
    
        #[test]
        pub fn event_metadata() {
            let mut client_builder = get_error_client_builder();
    
            let mut event_builder = get_event_builder();
    
            let mut metadata = HashMap::new();
            metadata.insert("key_one", "value 1");
            metadata.insert("key_two", "value 2");
    
            event_builder.set_meta_data(metadata.clone());
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
            
            assert_eq!(
                event.meta_data.clone().unwrap(),
                metadata
                    .into_iter()
                    .map(|(key, val)| {
                        (key.into(), val.into())
                    })
                    .collect()
            );
    
            event_builder.set_meta_data(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.meta_data.is_none())
        }
    
        #[test]
        pub fn event_feature_flag() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let feature_flag_base = FeatureFlag {
                feature_flag: "Feature Flag Test".into(),
                variant: Some("Feature Flag Variant Test".into())
            };
    
            event_builder.set_feature_flags(feature_flag_base.clone());
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
            
            let feature_flags = event.feature_flags.clone().unwrap();
            let feature_flag = feature_flags.get(0).unwrap();
    
            assert_eq!(feature_flag, &feature_flag_base);
    
            event_builder.set_feature_flags(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.feature_flags.is_none())
        }
    
        #[test]
        pub fn event_session() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_event_session = Session {
                id: "2".to_string(),
                started_at: chrono::Utc::now().with_minute(10).unwrap(),
                handled: 32,
                unhandled: 64,
            };
    
            let mut event_session_builder = Session::builder();
            event_session_builder
                .set_id(test_event_session.id.as_str())
                .set_started_at(test_event_session.started_at)
                .set_handled(test_event_session.handled)
                .set_unhandled(test_event_session.unhandled);
                
            event_builder.set_session(event_session_builder.build().unwrap());
            client_builder.set_events(event_builder.build().unwrap());
            
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(event.session.clone().unwrap(), test_event_session);
    
            event_builder.set_session(None);
            client_builder.set_events(event_builder.build().unwrap());
            
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.session.is_none())
        }
    
        #[test]
        pub fn event_device() {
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
    
            let test_runtime_version_clone = test_runtime_version.clone();
            let runtime_version = RuntimeVersion::builder()
                .set_android_api_level(
                    test_runtime_version_clone.android_api_level.as_deref()
                )
                .set_bottle(test_runtime_version_clone.bottle.as_deref())
                .set_celery(test_runtime_version_clone.celery.as_deref())
                .set_clang_version(test_runtime_version_clone.clang_version.as_deref())
                .set_cocos2dx(test_runtime_version_clone.cocos2dx.as_deref())
                .set_delayed_job(test_runtime_version_clone.delayed_job.as_deref())
                .set_django(test_runtime_version_clone.django.as_deref())
                .set_dotnet(test_runtime_version_clone.dotnet.as_deref())
                .set_dotnet_api_compatibility(
                    test_runtime_version_clone.dotnet_api_compatibility.as_deref()
                )
                .set_dotnet_clr(
                    test_runtime_version_clone.dotnet_clr.as_deref()
                )
                .set_dotnet_scripting_runtime(
                    test_runtime_version_clone.dotnet_scripting_runtime.as_deref()
                )
                .set_electron(test_runtime_version_clone.electron.as_deref())
                .set_event_machine(test_runtime_version_clone.event_machine.as_deref())
                .set_expo_app(test_runtime_version_clone.expo_app.as_deref())
                .set_expo_sdk(test_runtime_version_clone.expo_sdk.as_deref())
                .set_flask(test_runtime_version_clone.flask.as_deref())
                .set_gin(test_runtime_version_clone.gin.as_deref())
                .set_go(test_runtime_version_clone.go.as_deref())
                .set_java_type(test_runtime_version_clone.java_type.as_deref())
                .set_java_version(test_runtime_version_clone.java_version.as_deref())
                .set_jruby(test_runtime_version_clone.jruby.as_deref())
                .set_laravel(test_runtime_version_clone.laravel.as_deref())
                .set_lumen(test_runtime_version_clone.lumen.as_deref())
                .set_magento(test_runtime_version_clone.magento.as_deref())
                .set_mailman(test_runtime_version_clone.mailman.as_deref())
                .set_martini(test_runtime_version_clone.martini.as_deref())
                .set_negroni(test_runtime_version_clone.negroni.as_deref())
                .set_node(test_runtime_version_clone.node.as_deref())
                .set_os_build(test_runtime_version_clone.os_build.as_deref())
                .set_php(test_runtime_version_clone.php.as_deref())
                .set_python(test_runtime_version_clone.python.as_deref())
                .set_que(test_runtime_version_clone.que.as_deref())
                .set_rack(test_runtime_version_clone.rack.as_deref())
                .set_rails(test_runtime_version_clone.rails.as_deref())
                .set_rake(test_runtime_version_clone.rake.as_deref())
                .set_react_native(test_runtime_version_clone.react_native.as_deref())
                .set_react_native_js_engine(
                    test_runtime_version_clone.react_native_js_engine.as_deref()
                )
                .set_resque(test_runtime_version_clone.resque.as_deref())
                .set_revel(test_runtime_version_clone.revel.as_deref())
                .set_ruby(test_runtime_version_clone.ruby.as_deref())
                .set_shoryoken(test_runtime_version_clone.shoryoken.as_deref())
                .set_sidekiq(test_runtime_version_clone.sidekiq.as_deref())
                .set_silex(test_runtime_version_clone.silex.as_deref())
                .set_sinatra(test_runtime_version_clone.sinatra.as_deref())
                .set_spring_boot(test_runtime_version_clone.spring_boot.as_deref())
                .set_spring_framework(test_runtime_version_clone.spring_framework.as_deref())
                .set_swift(test_runtime_version_clone.swift.as_deref())
                .set_symfony(test_runtime_version_clone.symfony.as_deref())
                .set_tornado(test_runtime_version_clone.tornado.as_deref())
                .set_unity(test_runtime_version_clone.unity.as_deref())
                .set_unity_scripting_backend(
                    test_runtime_version_clone.unity_scripting_backend.as_deref()
                )
                .set_wordpress(test_runtime_version_clone.wordpress.as_deref())
                .build();
    
            assert_eq!(runtime_version, test_runtime_version);
    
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
    
                let mut client_builder = get_error_client_builder();
                let mut event_builder = get_event_builder();
    
                client_builder.set_events(
                    event_builder.set_device(
                        device
                    ).build().unwrap()
                );
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(test_device, event.device.clone().unwrap());
    
            event_builder.set_device(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.device.is_none());
        }
    
        #[test]
        pub fn event_app() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_app = App {
                id: "1".to_string().into(),
                version: "1.0".to_string().into(),
                version_code: 1.into(),
                bundle_version: "1.0".to_string().into(),
                code_bundle_id: "20".to_string().into(),
                build_uuid: "10".to_string().into(),
                release_stage: "15".to_string().into(),
                app_type: "rust".to_string().into(),
                dsym_uuids: ["acx".into(), "poi".into()].to_vec().into(),
                duration: 90000000.into(),
                duration_in_foreground: 800000.into(),
                in_foreground: true.into(),
                is_launching: true.into(),
                binary_arch: BinaryArch::Amd64.into(),
                running_on_rosetta: false.into(),
            };
    
            let mut app_builder = App::builder();
    
            let test_app_clone = test_app.clone();
            let app = app_builder
                .set_id(test_app_clone.id.as_deref())
                .set_version(test_app_clone.version.as_deref())
                .set_version_code(test_app_clone.version_code)
                .set_bundle_version(test_app_clone.bundle_version.as_deref())
                .set_code_bundle_id(test_app_clone.code_bundle_id.as_deref())
                .set_build_uuid(test_app_clone.build_uuid.as_deref())
                .set_release_stage(test_app_clone.release_stage.as_deref())
                .set_app_type(test_app_clone.app_type.as_deref())
                .set_dsym_uuids(test_app_clone.dsym_uuids)
                .set_duration(test_app_clone.duration)
                .set_duration_in_foreground(test_app_clone.duration_in_foreground)
                .set_in_foreground(test_app_clone.in_foreground)
                .set_is_launching(test_app_clone.is_launching)
                .set_binary_arch(test_app_clone.binary_arch)
                .set_running_on_rosetta(test_app_clone.running_on_rosetta)
                .build();
    
            assert_eq!(test_app, app);
    
            event_builder.set_app(app.clone());
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(app, event.app.clone().unwrap());
    
            event_builder.set_app(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.app.is_none())
        }
    
        #[test]
        pub fn event_user() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_user = User {
                id: "1".to_string().into(),
                name: "John Doe".to_string().into(),
                email: "jdoe@email.com".to_string().into()
            };
    
            let user = User::builder()
                .set_id(test_user.id.clone().unwrap().as_str())
                .set_name(test_user.name.clone().unwrap().as_str())
                .set_email(test_user.email.clone().unwrap().as_str())
                .build();
    
            assert_eq!(test_user, user);
    
            event_builder.set_user(user.clone());
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(user, event.user.clone().unwrap());
    
            event_builder.set_user(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.user.is_none())
        }
    
        #[test]
        pub fn event_project_packages() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let project_package = ["package 1", "package 2"].to_vec();
    
            event_builder.set_project_packages(project_package.clone());
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(
                event.project_packages.unwrap(),
                project_package.into_iter().map(
                    |item| item.into()
                ).collect::<Vec<String>>()
            );
    
            event_builder.set_project_packages(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.project_packages.is_none());
        }
    
        #[test]
        pub fn event_severity_reason() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let mut severity_reason_builder = SeverityReason::builder();
            let mut severity_reason_attribute_builder = SeverityReasonAttribute::builder();
            
            let test_severity_reason_attribute = SeverityReasonAttribute {
                error_class: "Car".to_string().into(),
                error_type: "Sparkplug".to_string().into(),
                exception_class: "Engine".to_string().into(),
                framework: "Unibody".to_string().into(),
                level: "Coupe".to_string().into(),
                signal_type: "Left".to_string().into(),
                violation_type: "Moving".to_string().into(),
            };
            
            let severity_reason_attribute = severity_reason_attribute_builder
                .set_error_class(test_severity_reason_attribute.error_class.as_deref().unwrap())
                .set_error_type(test_severity_reason_attribute.error_type.as_deref().unwrap())
                .set_exception_class(test_severity_reason_attribute.exception_class.as_deref().unwrap())
                .set_framework(test_severity_reason_attribute.framework.as_deref().unwrap())
                .set_level(test_severity_reason_attribute.level.as_deref().unwrap())
                .set_signal_type(test_severity_reason_attribute.signal_type.as_deref().unwrap())
                .set_violation_type(test_severity_reason_attribute.violation_type.as_deref().unwrap())
                .build()
            ;
    
            assert_eq!(severity_reason_attribute, test_severity_reason_attribute);
    
            let test_severity_reason = SeverityReason {
                severity_reason_type: SeverityReasonType::AppHang.into(),
                attributes: severity_reason_attribute.clone().into(),
                unhandled_overridden: true.into(),
            };
            
            let severity_reason = severity_reason_builder
                .set_severity_reason_type(test_severity_reason.severity_reason_type.clone())
                .set_attributes(test_severity_reason.attributes.clone())
                .set_unhandled_overridden(test_severity_reason.unhandled_overridden.clone())
                .build()
            ;
    
            assert_eq!(severity_reason, test_severity_reason);
    
            event_builder.set_severity_reason(severity_reason.clone());
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(event.severity_reason, severity_reason.into());
            
            event_builder.set_severity_reason(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(event.severity_reason, None);
        }
    
        #[test]
        pub fn event_severity() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_event_severity = Severity::Error;
    
            event_builder.set_severity(test_event_severity.clone());
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(test_event_severity, event.severity.unwrap().clone());
    
            event_builder.set_severity(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.severity.is_none());
        }
    
        #[test]
        pub fn event_unhandled() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_event_unhandled = true;
    
            event_builder.set_unhandled(test_event_unhandled);
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(test_event_unhandled, event.unhandled.unwrap());
    
            event_builder.set_unhandled(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.unhandled.is_none());
        }
    
        #[test]
        pub fn event_grouping_hash() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_event_grouping_hash = "Group";
    
            event_builder.set_grouping_hash(test_event_grouping_hash);
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(test_event_grouping_hash, event.grouping_hash.unwrap());
    
            event_builder.set_grouping_hash(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.grouping_hash.is_none());
        }
    
        #[test]
        pub fn event_context() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_event_context = "Random Context";
    
            event_builder.set_context(test_event_context);
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(test_event_context, event.context.unwrap());
    
            event_builder.set_context(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.context.is_none());
        }
    
        #[test]
        pub fn event_threads() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
            
            let test_stack_trace_code: StackTraceCode = (
                &[
                    (1 as usize, "Error"),
                    (2 as usize, "Another Error")
                ][..])
            .into();
    
            let stack_trace_code = StackTraceCode::builder()
                .set_code(test_stack_trace_code.code.clone())
                .build();
    
            assert_eq!(test_stack_trace_code, stack_trace_code);
            
            let test_stack_trace = StackTrace {
                file: "Filename".to_string(),
                line_number: 12,
                column_number: 24.into(),
                method: "Function".to_string(),
                in_project: true.into(),
                code: stack_trace_code.clone().into(),
                frame_address: "Frame Address".to_string().into(),
                load_address: "Load Address".to_string().into(),
                is_lr: true.into(),
                is_pc: false.into(),
                symbol_address: "Symbol Address".to_string().into(),
                macho_file: "Macho File".to_string().into(),
                macho_load_address: "Macho Load Address".to_string().into(),
                macho_uuid: "Macho UUID".to_string().into(),
                macho_vm_address: "Macho VM Adress".to_string().into(),
                code_identifier: "Code Identifier".to_string().into(),
            };
    
            let stack_trace_clone = test_stack_trace.clone();
    
            let stack_trace: Vec<StackTrace> = StackTrace::builder()
                .set_file(stack_trace_clone.file.as_ref())
                .set_line_number(stack_trace_clone.line_number)
                .set_column_number(stack_trace_clone.column_number)
                .set_method(stack_trace_clone.method.as_str())
                .set_in_project(stack_trace_clone.in_project)
                .set_code(stack_trace_clone.code)
                .set_frame_address(
                    stack_trace_clone.frame_address.unwrap().as_str()
                )
                .set_load_address(
                    stack_trace_clone.load_address.unwrap().as_str()
                )
                .set_is_lr(stack_trace_clone.is_lr)
                .set_is_pc(stack_trace_clone.is_pc)
                .set_symbol_address(
                    stack_trace_clone.symbol_address.unwrap().as_str()
                )
                .set_macho_file(stack_trace_clone.macho_file.unwrap().as_str())
                .set_macho_load_address(
                    stack_trace_clone.macho_load_address.unwrap().as_str()
                )
                .set_macho_uuid(stack_trace_clone.macho_uuid.unwrap().as_str())
                .set_macho_vm_address(
                    stack_trace_clone.macho_vm_address.unwrap().as_str()
                )
                .set_code_identifier(
                    stack_trace_clone.code_identifier.unwrap().as_str()
                )
                .build().unwrap().into()
            ;
            
            let test_event_thread = Thread {
                id: "2".to_string().into(),
                name: "Thread name".to_string().into(),
                error_reporting_thread: true.into(),
                stack_trace: stack_trace.into(),
                state: "State".to_string().into(),
                runtime_type: RuntimeType::BrowserJs.into(),
            };
    
            let thread: Vec<Thread> = Thread::builder()
                .set_id(test_event_thread.id.unwrap())
                .set_name(test_event_thread.name.unwrap())
                .set_error_reporting_thread(test_event_thread.error_reporting_thread.unwrap())
                .set_stack_trace(test_event_thread.stack_trace.unwrap())
                .set_state(test_event_thread.state.unwrap())
                .set_runtime_type(test_event_thread.runtime_type.unwrap())
                .build().into();
    
            event_builder.set_threads(thread.clone());
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(event.threads.unwrap(), thread);
    
            event_builder.set_threads(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.threads.is_none());
        }
    
        #[test]
        pub fn event_request() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_headers: HashMap<String, String> = [(
                "abc".to_string(),
                "def".to_string()
            )].into();
            
            let test_request = Request {
                client_ip: "Client IP".to_string().into(),
                headers: test_headers.into(),
                http_method: "Http Method".to_string().into(),
                url: "Url".to_string().into(),
                referer: "".to_string().into(),
            };
    
            let mut request_builder = Request::builder();
            request_builder
                .set_client_ip(test_request.client_ip.clone().as_deref())
                .set_headers(test_request.headers.clone())
                .set_http_method(test_request.http_method.clone().as_deref())
                .set_referer(test_request.referer.clone().as_deref())
                .set_url(test_request.url.clone().as_deref());
            let request = request_builder.build();
    
            assert_eq!(test_request, request);
    
            event_builder.set_request(request);
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(event.request.unwrap(), test_request);
    
            event_builder.set_request(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.request.is_none());
        }
    
        #[test]
        pub fn event_breadcrumbs() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_metadata: HashMap<String, String> = [(
                "key 1".to_string(),
                "value 1".to_string()
            ),
            (
                "key 2".to_string(),
                "value 2".to_string()
            )].into();
            
            let test_breadcrumb = Breadcrumb {
                timestamp: "01:02:03".to_string(),
                name: "Breadcrumb".to_string(),
                breadcrumb_type: BreadcrumbType::Request,
                meta_data: test_metadata.into(),
            };
    
            let mut breadcrumb_builder = Breadcrumb::builder();
            breadcrumb_builder
                .set_breadcrumb_type(test_breadcrumb.clone().breadcrumb_type)
                .set_metadata(test_breadcrumb.clone().meta_data)
                .set_name(test_breadcrumb.clone().name)
                .set_timestamp(test_breadcrumb.clone().timestamp);
            let breadcrumb = breadcrumb_builder.build().unwrap();
    
            assert_eq!(test_breadcrumb, breadcrumb);
    
            event_builder.set_breadcrumbs([breadcrumb.clone()].to_vec());
            client_builder.set_events(event_builder.build().unwrap());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!([test_breadcrumb].to_vec(), event.breadcrumbs.unwrap());
    
            event_builder.set_breadcrumbs(None);
            client_builder.set_events(event_builder.build().unwrap());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.breadcrumbs.is_none());
        }
    
        #[test]
        pub fn event_exceptions() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let mut test_code_map: HashMap<usize, String> = HashMap::new();
            test_code_map.insert(1, "Error".into());
            test_code_map.insert(2, "Another Error".to_string());
    
            let test_stack_trace_code: StackTraceCode
                = test_code_map.clone().into();
    
            assert_eq!(test_code_map, test_stack_trace_code.code);
            
            let mut stack_trace_code_builder = StackTraceCode::builder();
            stack_trace_code_builder
                .set_code(test_code_map);
    
            assert_eq!(test_stack_trace_code, stack_trace_code_builder.build());
    
            let test_stack_trace = StackTrace {
                file: "Filename".to_string(),
                line_number: 12,
                column_number: 24.into(),
                method: "Function".to_string(),
                in_project: true.into(),
                code: test_stack_trace_code.clone().into(),
                frame_address: "Frame Address".to_string().into(),
                load_address: "Load Address".to_string().into(),
                is_lr: true.into(),
                is_pc: false.into(),
                symbol_address: "Symbol Address".to_string().into(),
                macho_file: "Macho File".to_string().into(),
                macho_load_address: "Macho Load Address".to_string().into(),
                macho_uuid: "Macho UUID".to_string().into(),
                macho_vm_address: "Macho VM Adress".to_string().into(),
                code_identifier: "Code Identifier".to_string().into(),
            };
    
            let stack_trace = StackTrace::builder()
                .set_file(test_stack_trace.file.as_str())
                .set_line_number(test_stack_trace.line_number)
                .set_column_number(test_stack_trace.column_number)
                .set_method(test_stack_trace.method.as_str())
                .set_in_project(test_stack_trace.in_project)
                .set_code(test_stack_trace.code.clone())
                .set_frame_address(test_stack_trace.frame_address.as_deref())
                .set_load_address(test_stack_trace.load_address.as_deref())
                .set_is_lr(test_stack_trace.is_lr)
                .set_is_pc(test_stack_trace.is_pc)
                .set_symbol_address(test_stack_trace.symbol_address.as_deref())
                .set_macho_file(test_stack_trace.macho_file.as_deref())
                .set_macho_load_address(test_stack_trace.macho_load_address.as_deref())
                .set_macho_uuid(test_stack_trace.macho_uuid.as_deref())
                .set_macho_vm_address(test_stack_trace.macho_vm_address.as_deref())
                .set_code_identifier(test_stack_trace.code_identifier.as_deref())
                .build().unwrap();
    
            assert_eq!(test_stack_trace, stack_trace);
            
            let test_exception = Exception {
                error_class: "Error Class".to_string(),
                message: "Message".to_string().into(),
                stack_trace: stack_trace.into(),
                runtime_type: RuntimeType::BrowserJs.into()
            };
    
            let exception = Exception::builder()
                .set_error_class(test_exception.error_class.as_str())
                .set_message(test_exception.message.as_deref())
                .set_stack_trace(test_exception.stack_trace.clone())
                .set_runtime_type(test_exception.runtime_type.clone())
                .build().unwrap()
            ;
    
            assert_eq!(test_exception, exception);
    
            event_builder.set_exceptions(exception);
            client_builder.set_events(event_builder.build().unwrap());
    
            let event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!([test_exception].to_vec(), event.exceptions);
        }
    }
}