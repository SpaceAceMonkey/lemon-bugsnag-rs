use std::fmt::{Display, Formatter, Result};

use serde::Serialize;

/// Struct corresponding to the `events -> breadcrumbs -> breadcrumb_type` key 
/// in the BugSnag error-reporting API payload. Represents the type of 
/// breadcrumb providing additional context of an error
/// 
/// 
/// ```
/// use lemon_bugsnag_rs::error::payload::events::enums::breadcrumb_type::BreadcrumbType;
/// 
/// let breadcrumb_type_variant = BreadcrumbType::Process;
///
/// match breadcrumb_type_variant {
///     BreadcrumbType::Navigation => () /* Not this one */,
///     BreadcrumbType::Request => () /* Not this one */,
///     BreadcrumbType::User => () /* Not this one */,
///     BreadcrumbType::Process => {
///         // Ah, here we go
///         // Do stuff...
///     },
///     _ => () // Catch-all for remaining variants
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BreadcrumbType {
    /// Represents a Navigation breadcrumb type occuring while changing screens or 
    /// content is being displayed, with a defined destination and optionally a 
    /// previous location.
    Navigation,
    /// Represents a Request breadcrumb type occuring while sending and 
    /// receiving requests and responses.
    Request,
    /// Represents a Process breadcrumb type occuring while performing an 
    /// intensive task or query
    Process,
    /// Represents a Log breadcrumb type that are messages and severity sent to 
    /// a logging platform.
    Log,
    /// Represents an User breadcrumb type that occurs based on user actions 
    /// such as inputting text, button presses, etc.
    User,
    /// Represents a State breadcrumb type occuring when changing the overall
    /// state of an app, such as closing, or pausing, as well as device state 
    /// changes like memory or battery warnings and network connectivity changes
    State,
    /// Represents an Error breadcrumb type occuring when an error which was 
    /// reported to Bugsnag is encountered in the same session.
    Error,
    /// Represents Manual breadcrumb type which are User-defined, manually added
    /// breadcrumbs.
    Manual
}

impl Display for BreadcrumbType {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        let output = format!("{:?}", self).to_lowercase();

        write!(f, "{}", output)
    }
}

impl Serialize for BreadcrumbType {
    fn serialize<S>(&self, serializer: S) -> std::prelude::v1::Result<S::Ok, S::Error>
    where
        S: serde::Serializer
    {
        let output = format!("{:?}", self).to_lowercase();
        serializer.serialize_str(&output)
    }
}