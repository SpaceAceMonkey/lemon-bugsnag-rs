use std::collections::HashMap;

use super::bs_enum_event_error_breadcrumb_type::BsEnumEventErrorBreadcrumbType;

pub struct BsEventErrorBreadcrumb {
    pub timestamp: String,
    pub name: String,
    pub breadcrumb_type: BsEnumEventErrorBreadcrumbType,
    pub metadata: Option<HashMap<String, String>>
}