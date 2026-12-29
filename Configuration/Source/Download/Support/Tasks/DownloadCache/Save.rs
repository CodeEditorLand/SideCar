//! # Download::Support::Tasks::DownloadCache::Save: write the cache to `Cache.json`
//!
//! ## Contract
//!
//! - `Save(&self, <CachePath>) -> Result<()>`: writes tab-indented JSON with
//!   entries sorted alphabetically by key.
//!
//! ## Limits
//!
//! - A write failure propagates as an `anyhow` error; the file is rewritten
//!   whole.

impl Struct {
	/// Saves the current state of the cache to the `Cache.json` file.
	/// The JSON is pretty-printed with tabs for indentation.
	/// Entries are sorted alphabetically by key for consistency.
	pub(in crate::Download) fn Save(&self, CachePath:&Path) -> Result<()> {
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
		Hosted::File::WriteChangedBytes::Fn(CachePath, &Buffer)
			.map_err(anyhow::Error::msg)
			.with_context(|| {
			format!("Failed to write tab-formatted cache to {:?}", CachePath)
		})?;

		Ok(())
	}
}

use std::path::Path;

use anyhow::{Context, Result};
use serde::Serialize;

use super::Struct;
