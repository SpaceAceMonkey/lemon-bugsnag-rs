mod utility;
use lemon_bugsnag_rs::event::{error_payload::{error::Event, exception::Exception}, stack_trace::StackTrace};
use utility::{get_error_client_builder, get_event_builder};

mod error_event {
    use std::collections::HashMap;

    use bugsnag::Severity;
    use lemon_bugsnag_rs::{client, event::{self, enums::{runtime_type::RuntimeType, severity_reason_type::{self, SeverityReasonType}}, error_payload::{app::{App, AppBuilder}, breadcrumb::{self, Breadcrumb}, device::Device, enums::{binary_arch::BinaryArch, breadcrumb_type::BreadcrumbType}, error::{Event, EventBuilder}, exception::Exception, feature_flag::{self, FeatureFlag}, request::Request, session::{EventSession, EventSessionEvent}}, event_severity::{self, EventSeverity}, runtime_version::{RuntimeVersion, RuntimeVersionBuilder}, session::Session, severity_reason::{self, SeverityReason}, severity_reason_attribute::{self, SeverityReasonAttribute}, stack_trace::{self, StackTrace, StackTraceBuilder}, stack_trace_code::{self, StackTraceCode, StackTraceCodeBuilder}, thread::{EventThread, EventThreadBuilder}, user::{User, UserBuilder}}};
    use serde::Serialize;
    use tokio::runtime::Runtime;

    use crate::utility::{extract_event_at_index, get_error_client_builder, get_event_builder};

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

        let test_event_session = EventSession {
            id: "2".to_string(),
            started_at: "Some date".to_string(),
            events: EventSessionEvent {
                handled: 32,
                unhandled: 64,
            },
        };

        let mut event_session_builder = EventSession::builder();
        event_session_builder
            .set_id(test_event_session.id.as_str())
            .set_started_at(test_event_session.started_at.as_str())
            .set_events(test_event_session.events.clone());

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
            runtime_versions: 
                RuntimeVersion::builder()
                .set_android_api_level(Some("android_api_level".into()))
                .set_bottle(Some("bottle".into()))
                .set_celery(Some("Celery".into()))
                .set_clang_version(Some("clang_version".into()))
                .set_cocos2dx(Some("cocos2dx".into()))
                .set_delayed_job(Some("delayed_job".into()))
                .set_django(Some("django".into()))
                .set_dotnet(Some("dotnet".into()))
                .set_dotnet_api_compatibility(Some("dotnet_api_compatibility".into()))
                .set_dotnet_clr(Some("dotnet_clr".into()))
                .set_dotnet_scripting_runtime(Some("dotnet_scripting_runtime".into()))
                .set_electron(Some("electron".into()))
                .set_event_machine(Some("event_machine".into()))
                .set_expo_app(Some("expo_app".into()))
                .set_expo_sdk(Some("expo_sdk".into()))
                .set_flask(Some("flask".into()))
                .set_gin(Some("gin".into()))
                .set_go(Some("go".into()))
                .set_java_type(Some("java_type".into()))
                .set_java_version(Some("java_version".into()))
                .set_jruby(Some("jruby".into()))
                .set_laravel(Some("laravel".into()))
                .set_lumen(Some("lumen".into()))
                .set_magento(Some("magento".into()))
                .set_mailman(Some("mailman".into()))
                .set_martini(Some("martini".into()))
                .set_negroni(Some("negroni".into()))
                .set_node(Some("node".into()))
                .set_os_build(Some("os_build".into()))
                .set_php(Some("php".into()))
                .set_python(Some("python".into()))
                .set_que(Some("que".into()))
                .set_rack(Some("rack".into()))
                .set_rails(Some("rails".into()))
                .set_rake(Some("rake".into()))
                .set_react_native(Some("react_native".into()))
                .set_react_native_js_engine(Some("react_native_js_engine".into()))
                .set_resque(Some("resque".into()))
                .set_revel(Some("revel".into()))
                .set_ruby(Some("ruby".into()))
                .set_shoryoken(Some("shoryoken".into()))
                .set_sidekiq(Some("sidekiq".into()))
                .set_silex(Some("silex".into()))
                .set_sinatra(Some("sinatra".into()))
                .set_spring_boot(Some("spring_boot".into()))
                .set_spring_framework(Some("spring_framework".into()))
                .set_swift(Some("swift".into()))
                .set_symfony(Some("symfony".into()))
                .set_tornado(Some("tornado".into()))
                .set_unity(Some("unity".into()))
                .set_unity_scripting_backend(Some("unity_scripting_backend".into()))
                .set_wordpress(Some("wordpress".into()))
                .build().into()
                ,
            mac_catalyst_ios_version: Some("ios version".into()),
        };
        let mut client_builder = get_error_client_builder();
        let mut event_builder = get_event_builder();
        let mut device_builder = Device::builder();

        device_builder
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
        .set_mac_catalyst_ios_version(test_device.mac_catalyst_ios_version.clone());

        client_builder.set_events(
            event_builder.set_device(
                device_builder.build()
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

        let mut app_builder = App::builder();

        let app = app_builder
            .set_id("1")
            .set_version("1.0")
            .set_version_code(1)
            .set_bundle_version("1.0")
            .set_code_bundle_id("20")
            .set_build_uuid("10")
            .set_release_stage("15")
            .set_app_type("rust")
            .set_dsym_uuids(["acx", "poi"].to_vec().into())
            .set_duration(90000000)
            .set_duration_in_foreground(800000)
            .set_in_foreground(true)
            .set_is_launching(true)
            .set_binary_arch(BinaryArch::Amd64)
            .set_running_on_rosetta(false)
            .build();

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

        let mut user_builder = User::builder();
        let user = user_builder
            .set_id("1")
            .set_name("John Doe")
            .set_email("jdoe@email.com")
            .build()
        ;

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

        let test_event_severity = EventSeverity::Error;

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

        let stack_trace_clone = test_stack_trace.clone();

        let stack_trace: Vec<StackTrace> = StackTrace::builder()
            .set_file(stack_trace_clone.file)
            .set_line_number(stack_trace_clone.line_number)
            .set_column_number(stack_trace_clone.column_number)
            .set_method(stack_trace_clone.method)
            .set_in_project(stack_trace_clone.in_project)
            .set_code(stack_trace_clone.code)
            .set_frame_address(stack_trace_clone.frame_address)
            .set_load_address(stack_trace_clone.load_address)
            .set_is_lr(stack_trace_clone.is_lr)
            .set_is_pc(stack_trace_clone.is_pc)
            .set_symbol_address(stack_trace_clone.symbol_address)
            .set_macho_file(stack_trace_clone.macho_file)
            .set_macho_load_address(stack_trace_clone.macho_load_address)
            .set_macho_uuid(stack_trace_clone.macho_uuid)
            .set_macho_vm_address(stack_trace_clone.macho_vm_address)
            .set_code_identifier(stack_trace_clone.code_identifier)
            .build().unwrap().into()
        ;
        
        let test_event_thread = EventThread {
            id: "2".to_string().into(),
            name: "Thread name".to_string().into(),
            error_reporting_thread: true.into(),
            stack_trace: stack_trace.into(),
            state: "State".to_string().into(),
            runtime_type: RuntimeType::BrowserJs.into(),
        };

        let thread: Vec<EventThread> = EventThread::builder()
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

        event_builder.set_request(test_request.clone());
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
        
        let test_breadcrumb: Vec<Breadcrumb> = Breadcrumb {
            timestamp: "01:02:03".to_string(),
            name: "Breadcrumb".to_string(),
            breadcrumb_type: BreadcrumbType::Request,
            meta_data: test_metadata.into(),
        }.into();

        event_builder.set_breadcrumbs(test_breadcrumb.clone());
        client_builder.set_events(event_builder.build().unwrap());

        let mut event = extract_event_at_index(&client_builder, 0);

        assert_eq!(event.breadcrumbs.unwrap(), test_breadcrumb);

        event_builder.set_breadcrumbs(None);
        client_builder.set_events(event_builder.build().unwrap());

        event = extract_event_at_index(&client_builder, 0);

        assert!(event.breadcrumbs.is_none());
    }

    pub fn event_exceptions() {
        let mut client_builder = get_error_client_builder();
        let mut event_builder = get_event_builder();

        let test_stack_trace_code: StackTraceCode = (
            &[
                (1 as usize, "Error"),
                (2 as usize, "Another Error")
            ][..])
        .into();
        
        let test_stack_trace: Vec<StackTrace> = StackTrace {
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
        }.into();
        
        let test_exceptions: Vec<Exception> = Exception {
            error_class: "Error Class".to_string(),
            message: "Message".to_string().into(),
            stack_trace: test_stack_trace,
            runtime_type: RuntimeType::BrowserJs.into()
        }.into();


    }
}

#[test]
pub fn test_mutable_getters() {
    let mut builder = get_error_client_builder();
    let from_some = "test_mutable_getters() from some";
    let from_none = None;

    assert_ne!(builder.api_key(), None);
    // match builder.api_key_mut() {
    //     Some(api_key) => api_key = Some(from_some.to_string()),
    //     None => (),
    // }
    // *endpoint = from_some.clone(),
    //     None => {builder.set_endpoint(from_none.clone());},
    // }
    assert_eq!(builder.endpoint(), from_none.clone());

    *builder.endpoint_mut() = from_some.to_string().into();

    assert_eq!(builder.endpoint(), Some(from_some.into()));

    // This is not intended to be an exhaustive test. We just want to show
    // that you can mutate pieces of the returned struct.
    assert_ne!(builder.events(), None);
    let exception_error_class = "test_mutable_getters() error class".to_string();
    let event_context = "test_mutable_getters() event context";
    let stack_trace_file = "test_mutable_getters() stack trace file".to_string();
    let stack_trace_line_number = 128;
    let stack_trace_method = "test_mutable_getters() stack trace method".to_string();
    let test_events: Vec<Event> = [Event::builder().set_exceptions(
        Exception::builder()
        .set_error_class(exception_error_class)
        .set_stack_trace(
            StackTrace::builder()
            .set_file(stack_trace_file)
            .set_line_number(stack_trace_line_number)
            .set_method(stack_trace_method).build().unwrap()
        )
        .build().unwrap()
    )
    .set_context(event_context)
    .build().unwrap()].into();

    match builder.events_mut() {
        Some(events) => {
            *events = test_events.clone();
        },
        None => assert_eq!(true, false, "Unexpected None in events_mut().")
    }
    assert_eq!(builder.events(), Some(test_events))
}
