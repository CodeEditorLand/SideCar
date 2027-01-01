//! # Run::Support::Binary::SelectVendored: pick the highest vendored Node binary
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Binary>) -> Option<PathBuf>`: the highest-sorting version
//!   directory under `Root` holding `<version>/bin/<Binary>`, or
//!   `<version>/<Binary>` directly for the Windows distribution layout.
//!
//! ## Limits
//!
//! - A directory without the binary is ignored even when its name sorts high.

/// Selects the vendored Node binary under `Root` from the highest version
/// directory that holds `<version>/bin/<Binary>` (Unix distributions) or
/// `<version>/<Binary>` (Windows distributions), if one exists.
pub(in super::super::super) fn Fn(
	Root: &Path,

	Binary: &str,
) -> Option<PathBuf> {
	let Entries = std::fs::read_dir(Root).ok()?;

	let mut Versions: Vec<(String, PathBuf)> = Entries
		.flatten()
		.filter_map(|Each| {
			let Version = Each.file_name().to_string_lossy().to_string();

			let Candidate = [
				Each.path().join("bin").join(Binary),
				Each.path().join(Binary),
			]
			.into_iter()
			.find(|Candidate| Candidate.is_file())?;

			Some((Version, Candidate))
		})
		.collect();

	Versions.sort_by(|A, B| VersionKey::Fn(&B.0).cmp(&VersionKey::Fn(&A.0)));

	Versions.into_iter().next().map(|(_, Path)| Path)
}

use std::path::{Path, PathBuf};

use super::VersionKey;
