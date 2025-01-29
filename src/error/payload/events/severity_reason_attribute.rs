use serde::Serialize;

/// Struct corresponding to the `events -> severity_reason -> attribute` key in 
/// the BugSnag error-reporting API payload
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::severity_reason_attribute::SeverityReasonAttribute;
/// 
/// let severity_reason_attribute = SeverityReasonAttribute {
///     error_type: None,
///     level: None,
///     signal_type: None,
///     violation_type: None,
///     error_class: None,
///     framework: None,
///     exception_class: None
/// };
/// ```
#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SeverityReasonAttribute {
    /// Included for unhandledError severity reason
    pub error_type: Option<String>,
    /// Included for log severity reason
    pub level: Option<String>,
    /// Included for signal severity reason
    pub signal_type: Option<String>,
    /// Included for strictMode severity reason
    pub violation_type: Option<String>,
    /// Included for errorClass severity reason. Specifies the error class that 
    /// is automatically sent.
    pub error_class: Option<String>,
    /// Included for middleware severity reasons, specifies the middleware that 
    /// had an error.
    pub framework: Option<String>,
    /// Included for exceptionClass severity reason. Specifies the error class 
    /// that is automatically sent.
    pub exception_class: Option<String>
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl SeverityReasonAttribute {
    /// Retrieve a [SeverityReasonAttributeBuilder].
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::severity_reason_attribute::
    ///     SeverityReasonAttribute;
    /// 
    /// let mut sba = SeverityReasonAttribute::builder();
    /// ```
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

/// Builder used to generate a [SeverityReasonAttribute] struct.
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::severity_reason_attribute::
///     SeverityReasonAttribute;
/// 
/// // Generally, you get the builder this way, rather than creating an
/// // ExceptionBuilder struct manually.
/// let mut sb = SeverityReasonAttribute::builder();
/// ```
#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
pub struct SeverityReasonAttributeBuilder {
    /// The severity reason attribute
    severity_reason_attribute: SeverityReasonAttribute
}

#[cfg_attr(docsrs, doc(cfg(feature = "optional-builders")))]
#[cfg(feature = "optional-builders")]
impl SeverityReasonAttributeBuilder {
    /// Set the error_type field of the SeverityReasonAttribute struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::severity_reason_attribute::
    ///     SeverityReasonAttribute;
    /// 
    /// let mut sb = SeverityReasonAttribute::builder();
    /// 
    /// // Give the error_type a value.
    /// sb.set_error_type("E_ERROR");
    /// 
    /// // Unset the error_type.
    /// sb.set_error_type(None);
    /// ```
    pub fn set_error_type<'a>(
        &mut self,
        error_type: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.error_type = 
            error_type.into().map(|item| item.into());

        self
    }

    /// Set the level field of the SeverityReasonAttribute struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::severity_reason_attribute::
    ///     SeverityReasonAttribute;
    /// 
    /// let mut sb = SeverityReasonAttribute::builder();
    /// 
    /// // Give the level a value.
    /// sb.set_level("Error");
    /// 
    /// // Unset the level.
    /// sb.set_level(None);
    /// ```
    pub fn set_level<'a>(
        &mut self,
        level: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.level = 
            level.into().map(|item| item.into());

        self
    }

    /// Set the signal_type field of the SeverityReasonAttribute struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::severity_reason_attribute::
    ///     SeverityReasonAttribute;
    /// 
    /// let mut sb = SeverityReasonAttribute::builder();
    /// 
    /// // Give the signal_type a value.
    /// sb.set_signal_type("SIGSEGV");
    /// 
    /// // Unset the signal_type.
    /// sb.set_signal_type(None);
    /// ```
    pub fn set_signal_type<'a>(
        &mut self,
        signal_type: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.signal_type = 
            signal_type.into().map(|item| item.into());

        self
    }

    /// Set the violation_type field of the SeverityReasonAttribute struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::severity_reason_attribute::
    ///     SeverityReasonAttribute;
    /// 
    /// let mut sb = SeverityReasonAttribute::builder();
    /// 
    /// // Give the violation_type a value.
    /// sb.set_violation_type("NetworkOnMainThread");
    /// 
    /// // Unset the violation_type.
    /// sb.set_violation_type(None);
    /// ```
    pub fn set_violation_type<'a>(
        &mut self,
        violation_type: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.violation_type = 
            violation_type.into().map(|item| item.into());

        self
    }

    /// Set the error_class field of the SeverityReasonAttribute struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::severity_reason_attribute::
    ///     SeverityReasonAttribute;
    /// 
    /// let mut sb = SeverityReasonAttribute::builder();
    /// 
    /// // Give the error_class a value.
    /// sb.set_error_class("ActiveRecord::RecordNotFound");
    /// 
    /// // Unset the error_class.
    /// sb.set_error_class(None);
    /// ```
    pub fn set_error_class<'a>(
        &mut self,
        error_class: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.error_class = 
            error_class.into().map(|item| item.into());

        self
    }

    /// Set the framework field of the SeverityReasonAttribute struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::severity_reason_attribute::
    ///     SeverityReasonAttribute;
    /// 
    /// let mut sb = SeverityReasonAttribute::builder();
    /// 
    /// // Give the framework a value.
    /// sb.set_framework("Rack");
    /// 
    /// // Unset the framework.
    /// sb.set_framework(None);
    /// ```
    pub fn set_framework<'a>(
        &mut self,
        framework: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.framework = 
            framework.into().map(|item| item.into());

        self
    }

    /// Set the exception_class field of the SeverityReasonAttribute struct.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::severity_reason_attribute::
    ///     SeverityReasonAttribute;
    /// 
    /// let mut sb = SeverityReasonAttribute::builder();
    /// 
    /// // Give the exception_class a value.
    /// sb.set_exception_class("TypeMismatchException");
    /// 
    /// // Unset the exception_class.
    /// sb.set_exception_class(None);
    /// ```
    pub fn set_exception_class<'a>(
        &mut self,
        exception_class: impl Into<Option<&'a str>>
    ) -> &mut Self {
        self.severity_reason_attribute.exception_class = 
            exception_class.into().map(|item| item.into());

        self
    }

    /// Generate an [SeverityReasonAttribute] struct using the options you set 
    /// using the builder.
    /// 
    /// ```
    /// use lemon_bugsnag_rs::error::payload::events::
    ///     severity_reason_attribute::SeverityReasonAttribute;
    /// 
    /// let mut sb = SeverityReasonAttribute::builder();

    /// sb.set_error_type("E_ERROR")
    ///     .set_level("Error")
    ///     .set_signal_type("SIGSEGV")
    ///     .set_violation_type("NetworkOnMainThread")
    ///     .set_error_class("ActiveRecord::RecordNotFound")
    ///     .set_framework("Rack")
    ///     .set_exception_class("TypeMismatchException");
    /// 
    /// let severity_reason_attribute = sb.build();
    /// ```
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