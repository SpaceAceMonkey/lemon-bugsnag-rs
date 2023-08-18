use reqwest::Error;
use super::bs_error::BsError;

impl From<Error> for BsError {
    fn from(error: Error) -> Self {
        if error.is_builder() {
            Self::ClientBuildError(error.to_string())
        } else {
            Self::Unknown
        }

    }
}