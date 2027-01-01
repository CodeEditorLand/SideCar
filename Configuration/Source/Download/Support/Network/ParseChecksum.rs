//! # Download::Support::Network::ParseChecksum: find one digest in `SHASUMS256.txt`
//!
//! ## Contract
//!
//! - `Fn(<Text>, <FileName>) -> Option<String>`: the lower-case SHA-256 digest
//!   for the entry naming `FileName`.
//!
//! ## Limits
//!
//! - First matching entry wins; a missing entry yields `None`.

/// Parses the lower-case SHA-256 digest for `FileName` from a
/// `SHASUMS256.txt` body, if an entry names it.
pub(in super::super::super) fn Fn(
	Text: &str,

	FileName: &str,
) -> Option<String> {
	Text.lines()
		.filter_map(|Line| {
			let mut Parts = Line.split_whitespace();

			let Hash = Parts.next()?;

			let Name = Parts.next()?;

			(Name == FileName).then(|| Hash.to_ascii_lowercase())
		})
		.next()
}
