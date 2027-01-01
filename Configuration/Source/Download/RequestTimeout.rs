//! # Download::RequestTimeout: the total request timeout
//!
//! ## Contract
//!
//! - `Const: Duration = 600 s`: the total per-request timeout for the shared
//!   vendoring HTTP client (connect, headers and streamed body).
//!
//! ## Limits
//!
//! - Fixed at ten minutes; a zero value is refused before any download.

/// Total per-request timeout for the shared vendoring HTTP client.
///
/// Node.js distribution archives are large and a slow mirror can take a
/// while, but a peer that stops responding without closing the connection
/// must not hang the vendoring process forever. Ten minutes bounds the entire
/// request (connect, response headers, and the streamed body at
/// `DownloadFile::Fn`) while leaving ample room for a legitimate large
/// download.
pub const Const: Duration = Duration::from_secs(600);

use std::time::Duration;
