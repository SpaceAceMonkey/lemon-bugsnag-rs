use serde::Serialize;

#[derive(Clone, Debug, Serialize, Eq, PartialEq)]
pub struct User {
    pub id: Option<String>,
    pub name: Option<String>,
    // ToDo: Turn this into a feature flag? Perhaps something
    //   like "valid_emails", which would use this code
    //   rather than the current code.
    //   pub email: Option<SomeEmailStruct>
    pub email: Option<String>
}