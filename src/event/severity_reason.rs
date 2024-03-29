use serde::Serialize;

use super::{enums::severity_reason_type::SeverityReasonType, severity_reason_attribute::SeverityReasonAttribute};


#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SeverityReason {
    #[serde(rename(serialize = "type"))]
    pub severity_reason_type: Option<SeverityReasonType>,
    pub attributes: Option<SeverityReasonAttribute>,
    pub unhandled_overridden: Option<bool>
}

#[cfg(feature = "builders-when-all-public")]
impl SeverityReason {
    pub fn builder() -> SeverityReasonBuilder {
        SeverityReasonBuilder {
            severity_reason: SeverityReason {
                severity_reason_type: None,
                attributes: None,
                unhandled_overridden: None,
            }
        }
    }
}

#[cfg(feature = "builders-when-all-public")]
pub struct SeverityReasonBuilder {
    severity_reason: SeverityReason
}

#[cfg(feature = "builders-when-all-public")]
impl SeverityReasonBuilder {
    pub fn set_severity_reason_type(
        &mut self,
        severity_reason_type: impl Into<Option<SeverityReasonType>>
    ) -> &mut Self {
        self.severity_reason.severity_reason_type = 
            severity_reason_type.into();

        self
    }

    pub fn set_attributes(
        &mut self,
        attributes: impl Into<Option<SeverityReasonAttribute>>
    ) -> &mut Self {
        self.severity_reason.attributes = 
            attributes.into();

        self
    }

    pub fn set_unhandled_overridden(
        &mut self,
        unhandled_overridden: impl Into<Option<bool>>
    ) -> &mut Self {
        self.severity_reason.unhandled_overridden = 
            unhandled_overridden.into();

        self
    }

    pub fn build(&self) -> SeverityReason {
        self.severity_reason.clone()
    }
}