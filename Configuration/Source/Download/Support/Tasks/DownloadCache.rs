//! # Download::Support::Tasks::DownloadCache: the `Cache.json` download cache
//!
//! ## Contract
//!
//! - `Struct`: maps a composite key (sidecar/version/platform) to the full
//!   version string that was last downloaded successfully; `Load` and `Save`
//!   live in child leaves.
//!
//! ## Limits
//!
//! - Load recovers from a missing, unreadable or malformed file with an empty
//!   cache; Save writes tab-indented JSON sorted by key.

mod Load;

mod Save;

/// Schema for the `Cache.json` file.
///
/// Maps a composite key (sidecar/version/platform) to the full version string
/// that was last downloaded successfully.
#[derive(Serialize, Deserialize, Debug, Default)]
pub(in super::super::super) struct Struct {

	/// The core data structure for the cache.
	/// Key: A unique string like "x86_64-pc-windows-msvc/NODE/24".
	/// Value: The full version string, like "v24.0.0".
	pub(in super::super::super) Entries:BBTreeMap<String, String>,
}

use bbtree::unsync::BBTreeMap;

use serde::{Deserialize, Serialize};
