use serde::Serialize;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SeverityReasonAttribute {
    pub error_type: Option<String>,
    pub level: Option<String>,
    pub signal_type: Option<String>,
    pub violation_type: Option<String>,
    pub error_class: Option<String>,
    pub framework: Option<String>,
    pub exception_class: Option<String>
}

#[cfg(feature = "optional-builders")]
impl SeverityReasonAttribute {
    pub fn builder() -> SeverityReasonAttributeBuilder {
        SeverityReasonAttributeBuilder {
            severity_reason_attribute: SeverityReasonAttribute {
                error_type: None,
                level: None,
                signal_type: None,
                violation_type: None,
                error_class: None,
                framework: None,
                exception_class: None,
            }
        }
    }
}

#[cfg(feature = "optional-builders")]
pub struct SeverityReasonAttributeBuilder {
    severity_reason_attribute: SeverityReasonAttribute
}

#[cfg(feature = "optional-builders")]
impl SeverityReasonAttributeBuilder {
    pub fn set_error_type<'a>(
        &mut self,
        error_type: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.error_type = 
            error_type.into().map(|item| item.into());

        self
    }

    pub fn set_level<'a>(
        &mut self,
        level: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.level = 
            level.into().map(|item| item.into());

        self
    }

    pub fn set_signal_type<'a>(
        &mut self,
        signal_type: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.signal_type = 
            signal_type.into().map(|item| item.into());

        self
    }

    pub fn set_violation_type<'a>(
        &mut self,
        violation_type: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.violation_type = 
            violation_type.into().map(|item| item.into());

        self
    }

    pub fn set_error_class<'a>(
        &mut self,
        error_class: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.error_class = 
            error_class.into().map(|item| item.into());

        self
    }

    pub fn set_framework<'a>(
        &mut self,
        framework: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.framework = 
            framework.into().map(|item| item.into());

        self
    }

    pub fn set_exception_class<'a>(
        &mut self,
        exception_class: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.exception_class = 
            exception_class.into().map(|item| item.into());

        self
    }

    

    pub fn build(&self) -> SeverityReasonAttribute {
        self.severity_reason_attribute.clone()
    }
}


#[cfg(test)]
mod test {
    #[cfg(feature = "optional-builders")]
    #[test]
    pub fn test_error_payload_events_severity_reason_attribute_builder() {
        use crate::error::payload::events::severity_reason_attribute::SeverityReasonAttribute;

        let test_severity_reason_attribute = SeverityReasonAttribute {
            error_class: "Car".to_string().into(),
            error_type: "Sparkplug".to_string().into(),
            exception_class: "Engine".to_string().into(),
            framework: "Unibody".to_string().into(),
            level: "Coupe".to_string().into(),
            signal_type: "Left".to_string().into(),
            violation_type: "Moving".to_string().into(),
        };
            
       let mut severity_reason_attribute_builder =
            SeverityReasonAttribute::builder();
            
        let severity_reason_attribute = severity_reason_attribute_builder
            .set_error_class(test_severity_reason_attribute.error_class
                .as_deref().unwrap())
            .set_error_type(test_severity_reason_attribute.error_type
                .as_deref().unwrap())
            .set_exception_class(test_severity_reason_attribute.exception_class
                .as_deref().unwrap())
            .set_framework(test_severity_reason_attribute.framework.as_deref()
                .unwrap())
            .set_level(test_severity_reason_attribute.level.as_deref().unwrap())
            .set_signal_type(test_severity_reason_attribute.signal_type
                .as_deref().unwrap())
            .set_violation_type(test_severity_reason_attribute.violation_type
                .as_deref().unwrap())
            .build()
        ;

        assert_eq!(severity_reason_attribute, test_severity_reason_attribute);
    }
}