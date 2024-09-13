use std::fmt::Display;

/// Enum describing errors that can be returned from struct builders.
#[derive(Debug)]
pub enum BuilderError<'a> {
    MissingField(&'a str, Vec<&'a str>),
    ConflictingField(&'a str, Vec<&'a str>)
}

impl<'a> Display for BuilderError<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuilderError::MissingField(struct_name, fields) => {
                write!(f, "Struct {} is missing required field(s) {}.", struct_name, fields.join(", "))
            },
            BuilderError::ConflictingField(struct_name, fields) => {
                write!(f, "Struct {} has conflicting fields. You may only specify one of {}.", struct_name, fields.join(", "))
            }
        }
    }
}
