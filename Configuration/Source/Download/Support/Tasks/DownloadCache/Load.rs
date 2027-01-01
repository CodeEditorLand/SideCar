//! # Download::Support::Tasks::DownloadCache::Load: load the cache from `Cache.json`
//!
//! ## Contract
//!
//! - `Load(<CachePath>) -> Struct`: reads the cache; a missing, unreadable or
//!   malformed file warns and yields an empty cache.
//! - A malformed file includes a foreign or missing top-level field, a
//!   wrong-typed entry and a key or value that `DownloadCache::Validate`
//!   refuses (mechanism: `serde(deny_unknown_fields)` plus `Validate`).
//!
//! ## Limits
//!
//! - Never fails; a bad file starts the run with an empty cache.

impl TasksDownloadCache {
	/// Loads the cache from the `Cache.json` file in the base sidecar
	/// directory. If the file is missing, unreadable, or malformed, it warns
	/// and returns a new, empty cache.
	pub(in crate::Download) fn Load(CachePath: &Path) -> Self {
		if !CachePath.exists() {
			info!("Cache file not found. A new one will be created.");

			return Self::default();
		}

		let FileContents =
			S!(Take_Ok(fs::read_to_string(CachePath), Contents, Error, {
				warn!(
					"Failed to read cache file: {}. Starting with an empty \
					 cache.",
					Error
				);

				return Self::default();
			}));

		match serde_json::from_str::<Self>(&FileContents) {
			Ok(Cache) => {
				if let Err(Error) = Cache.Validate() {
					warn!(
						"Failed to validate cache file: {}. Starting with an \
						 empty cache.",
						Error
					);

					return Self::default();
				}

				info!("Successfully loaded download cache.");

				Cache
			},

			Err(Error) => {
				warn!(
					"Failed to parse cache file: {}. Starting with an empty \
					 cache.",
					Error
				);

				Self::default()
			},
		}
	}
}

use std::{fs, path::Path};

use log::{info, warn};

use super::TasksDownloadCache;
