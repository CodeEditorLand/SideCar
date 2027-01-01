//! # Download::Support::Network::ResolveLatestPatchVersion: map a major to its latest patch
//!
//! ## Contract
//!
//! - `Fn(<MajorVersion>, <AllVersions>) -> Option<String>`: the first index
//!   entry starting with `v<Major>.` (the index is newest first).
//!
//! ## Limits
//!
//! - The dot after the major keeps `2` from matching `v22.x`; no entry yields
//!   `None`.

/// Resolves a major version string (e.g., "22") to the first matching full
/// version in the fetched index (e.g., "v22.3.0"); the index is ordered
/// newest first, so this is the latest patch for that major.
pub(in super::super::super) fn Fn(
	MajorVersion: &str,

	AllVersions: &[NodeVersionInfo::NetworkNodeVersionInfo],
) -> Option<String> {
	let VersionPrefix = format!("v{}.", MajorVersion);

	AllVersions
		.iter()
		.find(|v| v.version.starts_with(&VersionPrefix))
		.map(|v| v.version.clone())
}

use super::NodeVersionInfo;
