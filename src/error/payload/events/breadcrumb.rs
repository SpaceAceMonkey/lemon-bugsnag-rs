use std::collections::HashMap;
use serde::Serialize;

use crate::common::builder::error::BuilderError;

use super::enums::breadcrumb_type::BreadcrumbType;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Breadcrumb {
    pub timestamp: String,
    pub name: String,
    #[serde(rename(serialize = "type"))]
    pub breadcrumb_type: BreadcrumbType,
    pub meta_data: Option<HashMap<String, String>>
}

#[cfg(feature = "convenience-intos")]
impl Into<Vec<Breadcrumb>> for Breadcrumb {
    fn into(self) -> Vec<Breadcrumb> {
        [self].into()
    }
}

#[cfg(feature = "optional-builders")]
impl Breadcrumb {
    pub fn builder() -> BreadcrumbBuilder {
        BreadcrumbBuilder::default()
    }
}

#[cfg(feature = "optional-builders")]
#[derive(Default)]
pub struct BreadcrumbBuilder {
    timestamp: String,
    name: String,
    breadcrumb_type: Option<BreadcrumbType>,
    meta_data: Option<HashMap<String, String>>
}

#[cfg(feature = "optional-builders")]
impl BreadcrumbBuilder {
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
        self.meta_data = metadata;

        self
    }

    pub fn build(&self) -> Result<Breadcrumb, BuilderError> {
        let mut missing_fields: Vec<String> = Vec::new();

        if self.timestamp == String::default() {
            missing_fields.push("timestamp".to_string());
        }
        if self.name == String::default() {
            missing_fields.push("name".to_string());
        }
        if self.breadcrumb_type.is_none() {
            missing_fields.push("breadcrumb_type".to_string());
        }

        if missing_fields.len() > 0 {
            Err(BuilderError::MissingField { 
                    context: "BreadcrumbBuilder".to_string(), 
                    fields: missing_fields
            })
        } else {
            Ok(
                Breadcrumb {
                    timestamp: self.timestamp.clone(),
                    name: self.name.clone(),
                    breadcrumb_type: self.breadcrumb_type.clone().unwrap(),
                    meta_data: self.meta_data.clone(),
                }
            )
        }
    }
}