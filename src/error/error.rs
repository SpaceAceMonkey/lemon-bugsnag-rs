use std::{error::Error as StdError, fmt::Display};

#[cfg(feature = "reqwest")]
use reqwest::Error as ReqwestError;
#[cfg(feature = "ureq")]
use ureq::Error as UreqError;

use serde_json::Error as JsonError;

#[derive(Debug)]
pub enum ErrorType {
    ClientBuildError,
    ClientRequestError,
    SerializeError,
    Unknown
}

#[derive(Debug)]
pub struct Error {
    error_type: ErrorType,
    error: String,
    source: Option<Box<dyn StdError>>
}

impl Error {
    pub fn new(error_type: ErrorType, error: impl Into<String>, source: Option<Box<dyn StdError>>) -> Error {
        Error { error_type: error_type, error: error.into(), source: source }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (error_type, error, source) = match self.error_type {
            ErrorType::ClientBuildError => ("ClientBuilderError", &self.error, &self.source),
            ErrorType::ClientRequestError => ("ClientRequestError", &self.error, &self.source),
            ErrorType::SerializeError => ("SerializeError", &self.error, &self.source),
            ErrorType::Unknown => ("Unknown", &self.error, &self.source),
        };

        write!(f, "{}: {} ({:?})", error_type, error, source)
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

#[cfg(feature = "reqwest")]
impl From<ReqwestError> for Error {
    fn from(error: ReqwestError) -> Self {
        if error.is_builder() {
            Error::new(
                ErrorType::ClientBuildError, 
                error.to_string(), 
                Some(Box::new(error)))
                
        }
        else if error.is_body() {
            Error::new(
                ErrorType::ClientRequestError, 
                error.to_string(), 
                Some(Box::new(error)))
        }
        else {
            Error::new(
                ErrorType::Unknown, 
                error.to_string(), 
                Some(Box::new(error)))
        }
    }
}

#[cfg(feature = "ureq")]
impl From<UreqError> for Error {
    fn from(error: UreqError) -> Self {
        match error {
            UreqError::Status(code, response) => {
                
            },
            UreqError::Transport(_) => todo!(),
        }
        // if error.is_builder() {
        //     Error::new(ErrorType::ClientBuildError, error.to_string(), Some(Box::new(error)))
        // }
        // else if error.is_body() {
        //     Error::new(ErrorType::ClientRequestError, error.to_string(), Some(Box::new(error)))
        // }
        // else {
        //     Error::new(ErrorType::Unknown, error.to_string(), Some(Box::new(error)))
        // }
    }
}

impl From<JsonError> for Error {
    fn from(error: JsonError) -> Self {
        Error::new(ErrorType::SerializeError, error.to_string(), Some(Box::new(error)))
    }
}

impl From<url::ParseError> for Error {
    fn from(error: url::ParseError) -> Self {
        Error::new(ErrorType::ClientBuildError, error.to_string(), Some(Box::new(error)))
    }
}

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
