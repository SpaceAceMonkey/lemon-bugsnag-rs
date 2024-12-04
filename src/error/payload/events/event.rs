use std::collections::HashMap;

use serde::Serialize;

#[cfg(feature = "optional-builders")]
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
    #[cfg(feature = "convenience-intos")]
    mod test_convenience_intos {
        use crate::error::payload::Event;

        #[test]
        fn test_event_into_vec_event() {
            let event = Event::default();
            let vec_event: Vec<Event> = event.clone().into();
        
            assert_eq!(vec_event, [event].to_vec());
        }

        #[test]
        fn test_event_into_option_vec_event() {
            let event = Event::default();
            let vec_event: Option<Vec<Event>> = event.clone().into();

            assert_eq!(vec_event, Some([event].into()));
        }
    }
    /// There is debate about whether or not it is worthwhile to write tests
    /// for getters and setters, but we found it helpful during development.
    #[cfg(feature = "optional-builders")]
    mod error_event_builders {
        use std::collections::HashMap;
        use crate::error::payload::events::{enums::{runtime_type::RuntimeType, severity::Severity}, exception::Exception, feature_flag::FeatureFlag, stack_trace::StackTrace, stack_trace_code::StackTraceCode};    
        use crate::test::test_error_utility::{extract_event_at_index, get_error_client_builder};        
        use crate::test::test_error_utility::get_event_builder;
        use crate::error::payload::events::{app::App, breadcrumb::Breadcrumb, device::Device, enums::{binary_arch::BinaryArch, breadcrumb_type::BreadcrumbType, severity_reason_type::SeverityReasonType}, request::Request, runtime_version::RuntimeVersion, session::Session, severity_reason::SeverityReason, severity_reason_attribute::SeverityReasonAttribute, thread::Thread, user::User};
        use chrono::Timelike;
            
        #[test]
        pub fn test_error_payload_events_builder_metadata() {
            let mut client_builder = get_error_client_builder();
    
            let mut event_builder = get_event_builder();
    
            let mut metadata = HashMap::new();
            metadata.insert("key_one", "value 1");
            metadata.insert("key_two", "value 2");
    
            event_builder.set_meta_data(metadata.clone());
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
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
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.meta_data.is_none())
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_feature_flag() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let feature_flag_base = FeatureFlag {
                feature_flag: "Feature Flag Test".into(),
                variant: Some("Feature Flag Variant Test".into())
            };
    
            event_builder.set_feature_flags(Some([feature_flag_base.clone()].into()));
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let mut event = extract_event_at_index(&client_builder, 0);
            
            let feature_flags = event.feature_flags.clone().unwrap();
            let feature_flag = feature_flags.get(0).unwrap();
    
            assert_eq!(feature_flag, &feature_flag_base);
    
            event_builder.set_feature_flags(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.feature_flags.is_none())
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_session() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_event_session = Session {
                id: "2".to_string(),
                started_at: chrono::Utc::now().with_minute(10).unwrap(),
                handled: 32,
                unhandled: 64,
            };

            event_builder.set_session(test_event_session.clone());
                
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
            
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(event.session.clone().unwrap(), test_event_session);
    
            event_builder.set_session(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
            
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.session.is_none())
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_device() {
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
    
            let mut client_builder =
                get_error_client_builder();
            let mut event_builder = get_event_builder();

            client_builder.set_events(Some(
                [event_builder.set_device(
                    test_device.clone()
                ).build().unwrap()].into()
            ));
    
            let mut event = extract_event_at_index(
                &client_builder
                , 0
            );
    
            assert_eq!(test_device, event.device.clone().unwrap());
    
            event_builder.set_device(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.device.is_none());
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_app() {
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
    
            event_builder.set_app(test_app.clone());
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(test_app, event.app.clone().unwrap());
    
            event_builder.set_app(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.app.is_none())
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_user() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_user = User {
                id: "1".to_string().into(),
                name: "John Doe".to_string().into(),
                email: "jdoe@email.com".to_string().into()
            };
    
            event_builder.set_user(test_user.clone());
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(test_user, event.user.clone().unwrap());
    
            event_builder.set_user(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.user.is_none())
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_project_packages() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let project_package = ["package 1", "package 2"].to_vec();
    
            event_builder.set_project_packages(project_package.clone());
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(
                event.project_packages.unwrap(),
                project_package.into_iter().map(
                    |item| item.into()
                ).collect::<Vec<String>>()
            );
    
            event_builder.set_project_packages(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.project_packages.is_none());
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_severity_reason() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();

            let severity_reason_attribute = SeverityReasonAttribute {
                error_class: "Car".to_string().into(),
                error_type: "Sparkplug".to_string().into(),
                exception_class: "Engine".to_string().into(),
                framework: "Unibody".to_string().into(),
                level: "Coupe".to_string().into(),
                signal_type: "Left".to_string().into(),
                violation_type: "Moving".to_string().into(),
            };
    
            let test_severity_reason = SeverityReason {
                severity_reason_type: SeverityReasonType::AppHang.into(),
                attributes: severity_reason_attribute.clone().into(),
                unhandled_overridden: true.into(),
            };

            event_builder.set_severity_reason(test_severity_reason.clone());
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(event.severity_reason, test_severity_reason.into());
            
            event_builder.set_severity_reason(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(event.severity_reason, None);
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_severity() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_event_severity = Severity::Error;
    
            event_builder.set_severity(test_event_severity.clone());
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(test_event_severity, event.severity.unwrap().clone());
    
            event_builder.set_severity(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.severity.is_none());
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_unhandled() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_event_unhandled = true;
    
            event_builder.set_unhandled(test_event_unhandled);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(test_event_unhandled, event.unhandled.unwrap());
    
            event_builder.set_unhandled(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.unhandled.is_none());
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_grouping_hash() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_event_grouping_hash = "Group";
    
            event_builder.set_grouping_hash(test_event_grouping_hash);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(test_event_grouping_hash, event.grouping_hash.unwrap());
    
            event_builder.set_grouping_hash(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.grouping_hash.is_none());
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_context() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_event_context = "Random Context";
    
            event_builder.set_context(test_event_context);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(test_event_context, event.context.unwrap());
    
            event_builder.set_context(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.context.is_none());
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_threads() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
            
            let stack_trace_code: StackTraceCode = (
                &[
                    (10 as usize, "PRINT \"HELLO WORLD\""),
                    (20 as usize, "PRINT GOTO 10")
                ][..])
            .into();

            let stack_trace = StackTrace {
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
                
            let test_event_threads: Vec<Thread> = [Thread {
                id: "2".to_string().into(),
                name: "Thread name".to_string().into(),
                error_reporting_thread: true.into(),
                stack_trace: vec![stack_trace].into(),
                state: "State".to_string().into(),
                runtime_type: RuntimeType::BrowserJs.into(),
            }].into();
    
            event_builder.set_threads(test_event_threads.clone());
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(event.threads.unwrap(), test_event_threads);
    
            event_builder.set_threads(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.threads.is_none());
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_request() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let test_headers: HashMap<String, String> = [(
                "Header-name".to_string(),
                "Header value".to_string()
            )].into();
            
            let test_request = Request {
                client_ip: "Client IP".to_string().into(),
                headers: test_headers.into(),
                http_method: "Http Method".to_string().into(),
                url: "Url".to_string().into(),
                referer: "".to_string().into(),
            };
        
            event_builder.set_request(test_request.clone());
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!(event.request.unwrap(), test_request);
    
            event_builder.set_request(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.request.is_none());
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_breadcrumbs() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();

            let test_metadata: HashMap<String, String> = [(
                "Metadata key 1".to_string(),
                "Metadata value 1".to_string()
            ),
            (
                "Metadata key 2".to_string(),
                "Metadata value 2".to_string()
            )].into();
    
            let test_breadcrumb = Breadcrumb {
                timestamp: "01:02:03".to_string(),
                name: "Breadcrumb".to_string(),
                breadcrumb_type: BreadcrumbType::Request,
                meta_data: test_metadata.into(),
            };
        
            event_builder.set_breadcrumbs([test_breadcrumb.clone()].to_vec());
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let mut event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!([test_breadcrumb].to_vec(), event.breadcrumbs.unwrap());
    
            event_builder.set_breadcrumbs(None);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            event = extract_event_at_index(&client_builder, 0);
    
            assert!(event.breadcrumbs.is_none());
        }
    
        #[cfg(feature = "optional-builders")]
        #[test]
        pub fn test_error_payload_events_builder_exceptions() {
            let mut client_builder = get_error_client_builder();
            let mut event_builder = get_event_builder();
    
            let mut test_code_map: HashMap<usize, String> = HashMap::new();
            test_code_map.insert(1, "Error".into());
            test_code_map.insert(2, "Another Error".to_string());
    
            let test_stack_trace_code: StackTraceCode
                = test_code_map.clone().into();
            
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
            
            let exception = Exception {
                error_class: "Error Class".to_string(),
                message: "Message".to_string().into(),
                stack_trace: [test_stack_trace.into()].into(),
                runtime_type: RuntimeType::BrowserJs.into()
            };
    
            event_builder.set_exceptions([exception.clone()]);
            client_builder.set_events([event_builder.build().unwrap()].to_vec());
    
            let event = extract_event_at_index(&client_builder, 0);
    
            assert_eq!([exception].to_vec(), event.exceptions);
        }
    }
}