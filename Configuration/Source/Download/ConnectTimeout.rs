//! # Download::ConnectTimeout: the connect timeout
//!
//! ## Contract
//!
//! - `Const: Duration = 30 s`: the TCP/TLS connect timeout for the shared
//!   vendoring HTTP client.
//!
//! ## Limits
//!
//! - Fixed at thirty seconds; a zero value is refused before any download.

/// TCP/TLS connect timeout for the shared vendoring HTTP client.
///
/// Reaching the Node.js distribution host should complete quickly. Thirty
/// seconds bounds DNS resolution and a stalled handshake without rejecting a
/// slow-but-live network, and is applied to every request made with the
/// client (the version index fetch and each archive download).
pub const Const: Duration = Duration::from_secs(30);

use std::time::Duration;
