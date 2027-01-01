//! # Download::Support::Network::NodeVersionInfo: one Node.js version entry
//!
//! ## Contract
//!
//! - `NetworkNodeVersionInfo`: the full release version string deserialized from the
//!   `nodejs.org` versions index.
//!
//! ## Limits
//!
//! - Only the `version` field is read; the index's other fields are ignored.

/// A single Node.js version entry from the official `nodejs.org` index.
///
/// Deserialized from the JSON response returned by the versions endpoint.
#[derive(Deserialize, Debug)]
pub(in super::super::super) struct NetworkNodeVersionInfo {

	/// The full release version string (e.g., `"v24.0.0"`).
	pub(in super::super::super) version:String,
}

use serde::Deserialize;
