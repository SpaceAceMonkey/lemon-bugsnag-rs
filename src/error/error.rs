use std::{error::Error as StdError, fmt::Display};

#[cfg(feature = "reqwest")]
use reqwest::Error as ReqwestError;

use serde_json::Error as JsonError;

// #[derive(Debug)]
// pub enum ErrorType {
//     // ToDo: Include additional information,
//     // such as the stack trace?
//     ClientBuildError(String),
//     ClientRequestError(String),
//     SerializeError(String),
//     Unknown
// }
#[derive(Debug)]
pub enum ErrorType {
    // ToDo: Include additional information,
    // such as the stack trace?
    ClientBuildError,
    ClientRequestError,
    SerializeError,
    Unknown
}

// impl Display for ErrorType {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         let (error_type, error) = match self {
//             ErrorType::ClientBuildError(error) => ("ClientBuilderError", error),
//             ErrorType::ClientRequestError(error) => ("ClientRequestError", error),
//             ErrorType::SerializeError(error) => ("SerializeError", error),
//             ErrorType::Unknown => ("Unknown", &"An unknown error has occurred".to_string()),
//         };

//         write!(f, "{}: {}", error_type, error)
//     }
// }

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
        let (error_type, error) = match self.error_type {
            ErrorType::ClientBuildError => ("ClientBuilderError", &self.error),
            ErrorType::ClientRequestError => ("ClientRequestError", &self.error),
            ErrorType::SerializeError => ("SerializeError", &self.error),
            ErrorType::Unknown => ("Unknown", &self.error),
        };

        write!(f, "{}: {}", error_type, error)
    }
}

impl From<BuilderError> for Error {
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
            Error::new(ErrorType::ClientBuildError, error.to_string(), Some(Box::new(error)))
        }
        else if error.is_body() {
            Error::new(ErrorType::ClientRequestError, error.to_string(), Some(Box::new(error)))
        }
        else {
            Error::new(ErrorType::Unknown, error.to_string(), Some(Box::new(error)))
        }
    }
}

impl From<JsonError> for Error {
    fn from(error: JsonError) -> Self {
        Error::new(ErrorType::SerializeError, error.to_string(), Some(Box::new(error)))
    }
}

/*
Part of the cobble() experiment. See BackendBuilderTrait for details.
ToDo: Remove this if we don't go with this solution.
*/
impl From<url::ParseError> for Error {
    fn from(error: url::ParseError) -> Self {
        Error::new(ErrorType::ClientBuildError, error.to_string(), Some(Box::new(error)))
    }
}

#[derive(Debug)]
pub enum BuilderError {
    MissingField(Vec<String>)
}

impl Display for BuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BuilderError::MissingField(fields) => {
                write!(f, "Struct is missing required field(s) {}", fields.join(", "))
            },
        }
    }
}
