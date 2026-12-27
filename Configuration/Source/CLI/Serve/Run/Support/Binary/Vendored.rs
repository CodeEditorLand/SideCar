//! # Run::Support::Binary::Vendored: the vendored Node binary for this platform
//!
//! ## Contract
//!
//! - `Fn() -> Option<PathBuf>`: selects the highest-sorting version directory
//!   under `<CARGO_MANIFEST_DIR>/<Triple>/NODE` holding `bin/node` on Unix or
//!   `node.exe` at the version root on Windows, matching each official
//!   distribution's archive layout.
//!
//! ## Limits
//!
//! - Returns `None` when the directory or binary is absent.

/// The vendored Node binary for this platform from the highest-sorting
/// version directory, if one exists.
pub(in super::super::super) fn Fn() -> Option<PathBuf> {
	let Root =
		Path::new(env!("CARGO_MANIFEST_DIR")).join(Triple::Fn()).join("NODE");

	SelectVendored::Fn(
		&Root,
		match std::env::consts::OS {
			"windows" => "node.exe",

			_ => "node",
		},
	)
}

use std::path::{Path, PathBuf};

use super::{SelectVendored, Triple};
