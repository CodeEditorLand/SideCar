//! # Run::Support::Binary::Vendored: the vendored Node binary for this platform
//!
//! ## Contract
//!
//! - `Fn() -> Option<PathBuf>`: selects the highest-sorting version directory
//!   under `<CARGO_MANIFEST_DIR>/<Triple>/NODE` holding `bin/node` on Unix or
//!   `node.exe` at the version root on Windows, matching each official
//!   distribution's archive layout; `<Triple>` comes from
//!   `Hosted::Platform::Target::Triple` and the selection from
//!   `Hosted::Platform::Node::Select_Vendored`.
//!
//! ## Limits
//!
//! - Returns `None` when the directory or binary is absent.

/// The vendored Node binary for this platform from the highest-sorting
/// version directory, if one exists.
pub(in super::super::super) fn Fn() -> Option<PathBuf> {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join(Hosted::Platform::Target::Triple(
			Hosted::Platform::OS::Const,
			Hosted::Platform::Arch::Const,
		))
		.join("NODE");

	Hosted::Platform::Node::Select_Vendored::Fn(
		&Root,
		if Hosted::Platform::Is_Windows::Const { "node.exe" } else { "node" },
	)
}

use std::path::{Path, PathBuf};
