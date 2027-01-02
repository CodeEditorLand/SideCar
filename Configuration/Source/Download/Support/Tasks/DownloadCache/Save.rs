//! # Download::Support::Tasks::DownloadCache::Save: write the cache to `Cache.json`
//!
//! ## Contract
//!
//! - `Save(&self, <CachePath>) -> Result<()>`: writes tab-indented JSON with
//!   entries sorted alphabetically by key.
//! - `MUST` validate every entry through `DownloadCache::Validate` before
//!   serializing and refuse an invalid entry with an `anyhow` error (mechanism:
//!   `Validate`).
//! - `MUST` publish the bytes through `Hosted::File::Writes::WriteChangedBytes::Fn`
//!   (unique temporary sibling plus rename; unchanged bytes are left
//!   untouched), so a failed write cannot leave a torn `Cache.json` (mechanism:
//!   the shared atomic writer).
//!
//! ## Limits
//!
//! - A write failure propagates as an `anyhow` error; the file is rewritten
//!   whole.

impl TasksDownloadCache {
	/// Saves the current state of the cache to the `Cache.json` file.
	/// The JSON is pretty-printed with tabs for indentation.
	/// Entries are sorted alphabetically by key for consistency.
	pub(in crate::Download) fn Save(&self, CachePath: &Path) -> Result<()> {
		self.Validate().map_err(anyhow::Error::msg).with_context(|| {
			format!("Refusing to write an invalid cache to {:?}", CachePath)
		})?;

		// `Entries` is an ordered map, so serialization is already sorted by
		// key.
		let CacheToSerialize = serde_json::json!({

			"Entries": &self.Entries
		});

		// Create an in-memory buffer to write the serialized JSON to.
		let mut Buffer = Vec::new();

		// Create a formatter that uses a tab character for indentation.
		let Formatter = serde_json::ser::PrettyFormatter::with_indent(b"	");

		// Create a serializer with our custom formatter.
		let mut Serializer =
			serde_json::Serializer::with_formatter(&mut Buffer, Formatter);

		// Serialize the sorted cache data into the buffer.
		CacheToSerialize.serialize(&mut Serializer)?;

		// Publish the buffer atomically through the shared file owner; an
		// unchanged cache is left untouched.
		Hosted::File::Writes::WriteChangedBytes::Fn(CachePath, &Buffer)
			.map_err(anyhow::Error::msg)
			.with_context(|| {
				format!(
					"Failed to write tab-formatted cache to {:?}",
					CachePath
				)
			})?;

		Ok(())
	}
}

use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;

use super::TasksDownloadCache;
