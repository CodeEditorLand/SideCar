//! # Run::Support::Path::Probe: find the first regular file among candidate names
//!
//! ## Contract
//!
//! - `Fn(<Directories>, <Names>) -> Option<PathBuf>`: searches directory by
//!   directory in order and returns the first regular file.
//!
//! ## Limits
//!
//! - No executable-bit check; a regular file wins.

/// First regular file among `Names`, searched directory by directory in the
/// order `Directories` gives them.
pub(in super::super::super) fn Fn(
	Directories: &[PathBuf],

	Names: &[String],
) -> Option<PathBuf> {
	for Directory in Directories {
		for CandidateName in Names {
			let Candidate = Directory.join(CandidateName);

			if Candidate.is_file() {
				return Some(Candidate);
			}
		}
	}

	None
}

use std::path::PathBuf;
