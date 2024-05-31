use std::fmt::Display;

use crate::common::error::{Error, ErrorType};

#[derive(Debug)]
pub enum BuilderError<'a> {
    MissingField(&'a str, Vec<&'a str>)
}

impl<'a> Display for BuilderError<'a> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuilderError::MissingField(struct_name, fields) => {
                write!(f, "Struct {} is missing required field(s) {}", struct_name, fields.join(", "))
            },
        }
    }
}

impl<'a> From<BuilderError<'a>> for Error {
  fn from(builder_error: BuilderError) -> Self {
      Error::new(
          ErrorType::ClientBuildError,
          builder_error.to_string(),
          None
      )
  }
}