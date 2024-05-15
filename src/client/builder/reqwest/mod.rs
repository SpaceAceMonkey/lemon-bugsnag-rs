#[cfg(all(feature = "error-client", feature = "async"))]
pub mod error_async;
#[cfg(all(feature = "error-client", feature = "sync"))]
pub mod error_sync;

#[cfg(all(feature = "session-client", feature = "async"))]
pub mod session_async;
// #[cfg(all(feature = "session-client", feature = "sync"))]
// pub mod session_sync;