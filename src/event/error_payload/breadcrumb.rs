use std::collections::HashMap;
use serde::Serialize;
use crate::error::BuilderError;

use super::enums::breadcrumb_type::BreadcrumbType;


#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Breadcrumb {
    pub timestamp: String,
    pub name: String,
    #[serde(rename(serialize = "type"))]
    pub breadcrumb_type: BreadcrumbType,
    pub metadata: Option<HashMap<String, String>>
}

impl Breadcrumb {
    pub fn builder() -> BreadcrumbBuilder {
        BreadcrumbBuilder::default()
    }
}

impl Into<Vec<Breadcrumb>> for Breadcrumb {
    fn into(self) -> Vec<Breadcrumb> {
        [self].into()
    }
}

#[derive(Default)]
pub struct BreadcrumbBuilder {
    // Copied fields from Breadcrumb struct rather
    // than using a single BreadCrumb field, because we
    // cannot derive Default for the Breadcrumb struct
    // as long as it contains an enum, which it does in the
    // form of the breadcrumb_type field. We decided
    // duplicating the fields in here was better than adding a
    // dummy variant, such as None, to the enum.
    timestamp: String,
    name: String,
    breadcrumb_type: Option<BreadcrumbType>,
    metadata: Option<HashMap<String, String>>
}

impl BreadcrumbBuilder {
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
        &mut self, breadcrumb_type: BreadcrumbType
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

    pub fn build(&mut self) -> Result<Breadcrumb, BuilderError> {
        // ToDo: See notes on NotifierDependenciesBuilder build() function.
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
            Err(BuilderError::MissingField(missing_fields))
        } else {
            Ok(
                Breadcrumb {
                    timestamp: self.timestamp.clone(),
                    name: self.name.clone(),
                    breadcrumb_type: self.breadcrumb_type.clone().unwrap(),
                    metadata: self.metadata.clone(),
                }
            )
        }
    }
}