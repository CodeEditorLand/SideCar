//! # Download::Support::Tasks::DownloadCache: the `Cache.json` download cache
//!
//! ## Contract
//!
//! - `TasksDownloadCache`: maps a composite key (sidecar/version/platform) to
//!   the full version string that was last downloaded successfully; `Load` and
//!   `Save` live in child leaves.
//! - `Cache.json` is the external checked-in manifest at
//!   `Element/SideCar/Cache.json` (read by Maintain's `Build::Package::Source`
//!   and `Derive::Runtime::Extract`) and the external wire file of the
//!   vendoring run; it is not internal derived state and stays JSON with the
//!   exact `{ Entries }` schema.
//! - `MUST` decode only the exact `Entries` field
//!   (`#[serde(deny_unknown_fields)]`), so a foreign top-level field, a missing
//!   `Entries` or a wrong-typed value is malformed.
//! - `Validate` `MUST` refuse an entry key that is not three non-empty
//!   `/`-separated segments (`<triple>/<sidecar>/<major>`) or an empty version
//!   string (mechanism: one `split('/')` pass over every entry); `Load` treats
//!   the refusal as malformed and `Save` refuses to write the cache.
//!
//! ## Limits
//!
//! - Load recovers from a missing, unreadable or malformed file with an empty
//!   cache; Save writes tab-indented JSON sorted by key atomically through
//!   `Hosted::File::Writes::WriteChangedBytes` and leaves an unchanged file untouched.

mod Load;

mod Save;

/// Schema for the `Cache.json` file.
///
/// Maps a composite key (sidecar/version/platform) to the full version string
/// that was last downloaded successfully.
#[derive(Serialize, Deserialize, Debug, Default)]
#[serde(deny_unknown_fields)]
pub(in super::super::super) struct TasksDownloadCache {
	/// The core data structure for the cache.
	/// Key: A unique string like "x86_64-pc-windows-msvc/NODE/24".
	/// Value: The full version string, like "v24.0.0".
	pub(in super::super::super) Entries: BBTreeMap<String, String>,
}

impl TasksDownloadCache {
	/// Refuse a key that is not `<triple>/<sidecar>/<major>` with non-empty
	/// segments or a value that is an empty version string.
	pub(in super::super::super) fn Validate(&self) -> Result<(), String> {
		for (Key, Version) in &self.Entries {
			let mut Segments = Key.split('/');

			let (Some(Triple), Some(Sidecar), Some(Major), None) = (
				Segments.next(),
				Segments.next(),
				Segments.next(),
				Segments.next(),
			) else {
				return Err(format!(
					"cache key '{Key}' is not <triple>/<sidecar>/<major>"
				));
			};

			if Triple.is_empty() || Sidecar.is_empty() || Major.is_empty() {
				return Err(format!("cache key '{Key}' has an empty segment"));
			}

			if Version.is_empty() {
				return Err(format!("cache value for '{Key}' is empty"));
			}
		}

		Ok(())
	}
}

use bbtree::unsync::BBTreeMap;
use serde::{Deserialize, Serialize};
