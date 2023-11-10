use reqwest::Error;
use serde_json::Error as JsonError;

#[derive(Debug)]
pub enum BsError {
    // ToDo: Include additional information,
    // such as the stack trace?
    ClientBuildError(String),
    ClientRequestError(String),
    SerializeError(String),
    Unknown
}

impl From<Error> for BsError {
    fn from(error: Error) -> Self {
        if error.is_builder() {
            Self::ClientBuildError(error.to_string())
        }
        else if error.is_body() {
            Self::ClientRequestError(error.to_string())
        }
        else {
            Self::Unknown
        }
    }
}

impl From<JsonError> for BsError {
    fn from(error: JsonError) -> Self {
        Self::SerializeError(error.to_string())
    }
}