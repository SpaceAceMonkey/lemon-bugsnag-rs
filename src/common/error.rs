use std::{error::Error as StdError, fmt::Display};
use serde_json::Error as JsonError;
use super::builder::error::BuilderError;

#[cfg(feature = "reqwest")]
use reqwest::Error as ReqwestError;

#[derive(Debug)]
pub enum ErrorType {
    /// For build errors caused by our own code.
    ClientBuildError(BuilderError),
    /// For build errors caused by external code.
    ClientBuildErrorForeign,
    ClientRequestError,
    SerializeError,
    Unknown
}

#[derive(Debug)]
pub struct Error {
    pub error_type: ErrorType,
    pub error: String,
    pub source: Option<Box<dyn StdError>>
}

impl Error {
    pub fn new(error: impl Into<String>, error_type: ErrorType, source: Option<Box<dyn StdError>>) -> Error {
        Error { error_type: error_type, error: error.into(), source: source }
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (error_type, error, source) = match self.error_type {
            ErrorType::ClientBuildError(_) => ("ClientBuilderError", &self.error, &self.source),
            ErrorType::ClientBuildErrorForeign => ("ClientBuilderErrorForeign", &self.error, &self.source),
            ErrorType::ClientRequestError => ("ClientRequestError", &self.error, &self.source),
            ErrorType::SerializeError => ("SerializeError", &self.error, &self.source),
            ErrorType::Unknown => ("Unknown", &self.error, &self.source),
        };

        write!(f, "{}: {} ({:?})", error_type, error, source)
    }
}

impl StdError for Error {}

impl From<BuilderError> for Error {
    fn from(builder_error: BuilderError) -> Self {
        Error::new(
            builder_error.to_string(),
            ErrorType::ClientBuildError(builder_error),
            None
        )
    }
}

#[cfg(all(feature = "reqwest", feature = "convenience-intos"))]
impl Into<Vec<Error>> for Error {
    fn into(self) -> Vec<Error> {
        let mut vector = Vec::new();
        vector.push(self);

        vector
    }
}

#[cfg(feature = "reqwest")]
impl From<ReqwestError> for Error {
    fn from(error: ReqwestError) -> Self {
        if error.is_builder() {
            Error::new(
                error.to_string(),
                ErrorType::ClientBuildErrorForeign,
                Some(Box::new(error)))
                
        }
        else if error.is_body() {
            Error::new(
                error.to_string(), 
                ErrorType::ClientRequestError, 
                Some(Box::new(error)))
        }
        else {
            Error::new(
                error.to_string(), 
                ErrorType::Unknown, 
                Some(Box::new(error)))
        }
    }
}

impl From<JsonError> for Error {
    fn from(error: JsonError) -> Self {
        Error::new(
            error.to_string()
            , ErrorType::SerializeError
            , Some(Box::new(error))
        )
    }
}

impl From<url::ParseError> for Error {
    fn from(error: url::ParseError) -> Self {
        Error::new(
            error.to_string()
            , ErrorType::ClientBuildErrorForeign
            , Some(Box::new(error))
        )
    }
}

#[derive(Debug, Default)]
pub struct ErrorStack {
    pub errors: Vec<Error>
}

impl Display for ErrorStack {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for error in &self.errors {
            write!(f, "{}\n", error)?;
        }

        Ok(())
    }
}   

impl StdError for ErrorStack {}

impl From<Error> for ErrorStack {
    fn from(error: Error) -> Self {
        let mut vector = Vec::new();
        vector.push(error);

        ErrorStack { errors: vector }
    }
}

#[cfg(feature = "reqwest")]
impl From<ReqwestError> for ErrorStack {
    fn from(error: ReqwestError) -> Self {
        Error::from(error).into()
    }
}

impl From<BuilderError> for ErrorStack {
    fn from(builder_error: BuilderError) -> Self {
        Error::from(builder_error).into()
    }
}