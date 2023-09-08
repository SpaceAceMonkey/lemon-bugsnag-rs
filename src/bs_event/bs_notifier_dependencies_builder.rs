use crate::bs_error::bs_builder_error::BsBuilderError;

use super::bs_notifier_dependencies::BsNotifierDependencies;

#[derive(Default)]
pub struct BsNotifierDependenciesBuilder {
    dependencies: BsNotifierDependencies
}

impl BsNotifierDependenciesBuilder {
    pub fn set_name(&mut self, name: impl Into<String>) -> &mut Self {
        self.dependencies.name = name.into();

        self
    }

    pub fn set_version(&mut self, version: impl Into<String>) -> &mut Self {
        self.dependencies.version = version.into();

        self
    }

    pub fn set_url(&mut self, url: impl Into<String>) -> &mut Self {
        self.dependencies.url = url.into();

        self
    }

    pub fn build(self) -> Result<BsNotifierDependencies, BsBuilderError> {
        // ToDo: Is it worth worrying about needlessly calling Vec::new(),
        // here? We will only use this vector if one or more fields on the
        // dependencies struct have no value.
        // Maybe turn this into an option, check for None, and call new()
        // only when necessary? Seems kind of complicated, but it's bound
        // to generate fewer instructions than calling Vec::new() does,
        // except in cases where a field has no value, and Vec::new() gets
        // called, anyway.
        let mut missing_fields: Vec<String> = Vec::new();

        // ToDo: If these were Option<String> on the BsNotifierDependencies
        // struct, it would be simple to check for None, here. However, we
        // are trying to keep the structs as close as possible to the API
        // documentation, and these fields are required for API calls, and
        // thus making them Option<String>s would break parity between our
        // structs and the API requirements. What do?
        let empty_string: String = "".into();
        if self.dependencies.name == empty_string {
            missing_fields.push("name".into());
        }
        if self.dependencies.version == empty_string {
            missing_fields.push("version".into());
        }
        if self.dependencies.url == empty_string {
            missing_fields.push("url".into());
        }

        if missing_fields.len() > 0 {
            Err(BsBuilderError::MissingField(missing_fields))
        } else {
            Ok(self.dependencies)
        }
    }
}