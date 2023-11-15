use std::{error::Error, fmt::Display};

use reqwest::Error as ReqwestError;
use serde_json::Error as JsonError;

use super::bs_enum_builder_error::BsEnumBuilderError;

// #[derive(Debug)]
// pub enum BsErrorType {
//     // ToDo: Include additional information,
//     // such as the stack trace?
//     ClientBuildError(String),
//     ClientRequestError(String),
//     SerializeError(String),
//     Unknown
// }
#[derive(Debug)]
pub enum BsErrorType {
    // ToDo: Include additional information,
    // such as the stack trace?
    ClientBuildError,
    ClientRequestError,
    SerializeError,
    Unknown
}

// impl Display for BsErrorType {
//     fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
//         let (error_type, error) = match self {
//             BsErrorType::ClientBuildError(error) => ("ClientBuilderError", error),
//             BsErrorType::ClientRequestError(error) => ("ClientRequestError", error),
//             BsErrorType::SerializeError(error) => ("SerializeError", error),
//             BsErrorType::Unknown => ("Unknown", &"An unknown error has occurred".to_string()),
//         };

//         write!(f, "{}: {}", error_type, error)
//     }
// }

#[derive(Debug)]
pub struct BsError {
    error_type: BsErrorType,
    error: String,
    source: Option<Box<dyn Error>>
}

impl BsError {
    pub fn new(error_type: BsErrorType, error: String, source: Option<Box<dyn Error>>) -> BsError {
        BsError { error_type: error_type, error: error, source: source }
    }
}

impl Display for BsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (error_type, error) = match self.error_type {
            BsErrorType::ClientBuildError => ("ClientBuilderError", &self.error),
            BsErrorType::ClientRequestError => ("ClientRequestError", &self.error),
            BsErrorType::SerializeError => ("SerializeError", &self.error),
            BsErrorType::Unknown => ("Unknown", &self.error),
        };

        write!(f, "{}: {}", error_type, error)
    }
}

impl From<BsEnumBuilderError> for BsError {
    fn from(builder_error: BsEnumBuilderError) -> Self {
        BsError::new(
            BsErrorType::ClientBuildError,
            builder_error.to_string(),
            None
        )
    }
}

impl From<ReqwestError> for BsError {
    fn from(error: ReqwestError) -> Self {
        if error.is_builder() {
            BsError::new(BsErrorType::ClientBuildError, error.to_string(), Some(Box::new(error)))
        }
        else if error.is_body() {
            BsError::new(BsErrorType::ClientRequestError, error.to_string(), Some(Box::new(error)))
        }
        else {
            BsError::new(BsErrorType::Unknown, error.to_string(), Some(Box::new(error)))
        }
    }
}

impl From<JsonError> for BsError {
    fn from(error: JsonError) -> Self {
        BsError::new(BsErrorType::SerializeError, error.to_string(), Some(Box::new(error)))
    }
}

/*
Part of the cobble() experiment. See BsBackendBuilderTrait for details.
ToDo: Remove this if we don't go with this solution.
*/
impl From<url::ParseError> for BsError {
    fn from(error: url::ParseError) -> Self {
        BsError::new(BsErrorType::ClientBuildError, error.to_string(), Some(Box::new(error)))
    }
}
