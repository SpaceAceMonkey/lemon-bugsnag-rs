use std::collections::HashMap;

use crate::bs_error::bs_enum_builder_error::BsEnumBuilderError;

use super::{bs_enum_event_error_breadcrumb_type::BsEnumEventErrorBreadcrumbType, bs_event_error_breadcrumb::BsEventErrorBreadcrumb};

#[derive(Default)]
pub struct BsEventErrorBreadcrumbBuilder {
    // Copied fields from BsEventErrorBreadcrumb struct rather
    // than using a single BsEventBreadCrumb field, because we
    // cannot derive Default for the BsEventBreadcrumb struct
    // as long as it contains an enum, which it does in the
    // form of the breadcrumb_type field. We decided
    // duplicating the fields in here was better than adding a
    // dummy variant, such as None, to the enum.
    pub timestamp: String,
    pub name: String,
    pub breadcrumb_type: Option<BsEnumEventErrorBreadcrumbType>,
    pub metadata: Option<HashMap<String, String>>
}

impl BsEventErrorBreadcrumbBuilder {
    // ToDo: Should we validate the timestamp, either here
    // or in the build() function? The BugSnag
    // documentation specified ISO 8601 formatting.
    // ^^ Related: Does the BugSnag API actually reject
    // malformed dates?
    pub fn set_timestamp(
        &mut self, timestamp: impl Into<String>
    ) -> &mut Self {
        self.timestamp = timestamp.into();

        self
    }

    pub fn set_name(
        &mut self, name: impl Into<String>
    ) -> &mut Self {
        self.name = name.into();

        self
    }

    pub fn set_breadcrumb_type(
        &mut self, breadcrumb_type: BsEnumEventErrorBreadcrumbType
    ) -> &mut Self {
        self.breadcrumb_type = Some(breadcrumb_type);

        self
    }

    pub fn set_metadata(
        &mut self, metadata: Option<HashMap<String, String>>
    ) -> &mut Self {
        self.metadata = metadata;

        self
    }

    pub fn build(&mut self) -> Result<BsEventErrorBreadcrumb, BsEnumBuilderError> {
        // ToDo: See notes on BsNotifierDependenciesBuilder build() function.
        let mut missing_fields: Vec<String> = Vec::new();

        if self.timestamp == String::default() {
            missing_fields.push("timestamp".into());
        }
        if self.name == String::default() {
            missing_fields.push("name".into());
        }
        if self.breadcrumb_type.is_none() {
            missing_fields.push("breadcrumb_type".into());
        }

        if missing_fields.len() > 0 {
            Err(BsEnumBuilderError::MissingField(missing_fields))
        } else {
            Ok(
                BsEventErrorBreadcrumb {
                    timestamp: self.timestamp.clone(),
                    name: self.name.clone(),
                    breadcrumb_type: self.breadcrumb_type.clone().unwrap(),
                    metadata: self.metadata.clone(),
                }
            )
        }
    }
}