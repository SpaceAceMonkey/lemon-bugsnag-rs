use std::collections::HashMap;

use serde::Serialize;

use super::{bs_enum_event_error_breadcrumb_type::BsEnumEventErrorBreadcrumbType, bs_event_error_breadcrumb_builder::BsEventErrorBreadcrumbBuilder};

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BsEventErrorBreadcrumb {
    pub timestamp: String,
    pub name: String,
    #[serde(rename(serialize = "type"))]
    pub breadcrumb_type: BsEnumEventErrorBreadcrumbType,
    pub metadata: Option<HashMap<String, String>>
}

impl BsEventErrorBreadcrumb {
    pub fn builder() -> BsEventErrorBreadcrumbBuilder {
        BsEventErrorBreadcrumbBuilder::default()
    }
}

impl Into<Vec<BsEventErrorBreadcrumb>> for BsEventErrorBreadcrumb {
    fn into(self) -> Vec<BsEventErrorBreadcrumb> {
        [self].into()
    }
}