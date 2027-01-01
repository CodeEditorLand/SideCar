//! # Download::LogEnvironmentVariable: the log level environment key
//!
//! ## Contract
//!
//! - `Const: &str = "RUST_LOG"`: the environment variable `Logger::Fn` reads,
//!   defaulting to `"info"` when unset.
//!
//! ## Limits
//!
//! - Supported levels: `error`, `warn`, `info`, `debug`, `trace`.

/// Environment variable that controls the log level filter.
///
/// [`Logger::Fn`](super::Logger::Fn) reads this variable, defaulting to
/// `"info"` if unset. Supported levels: `error`, `warn`, `info`, `debug`,
/// `trace`.
pub const Const: &str = "RUST_LOG";
