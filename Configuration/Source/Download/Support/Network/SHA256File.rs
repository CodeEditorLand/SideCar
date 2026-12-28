//! # Download::Support::Network::SHA256File: hash a file with SHA-256
//!
//! ## Contract
//!
//! - `Fn(<Path>) -> Result<String>`: lower-case hex SHA-256 of the file at
//!   `Path`, delegated to `Hosted::Digest::File::Fn`.
//!
//! ## Limits
//!
//! - An unreadable file propagates as an `anyhow` error.

/// Lower-case hex SHA-256 of the file at `Path`.
pub(in super::super::super) fn Fn(Path:&Path) -> Result<String> {

	Hosted::Digest::File::Fn(Path).map_err(anyhow::Error::msg)
}

use std::path::Path;

use anyhow::Result;
