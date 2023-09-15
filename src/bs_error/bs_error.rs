#[derive(Debug)]
pub enum BsError {
    // ToDo: Include additional information,
    // such as the stack trace?
    ClientBuildError(String),
    Unknown
}
