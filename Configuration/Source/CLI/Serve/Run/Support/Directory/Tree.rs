//! # Run::Support::Directory::Tree: resolve the tree directory from the environment
//!
//! ## Contract
//!
//! - `Fn(<Explicit>) -> Result<PathBuf, String>`: `--Tree`, `LandTree`, or the
//!   current directory when it holds `serve.js` through `ResolveTree::Fn`.
//!
//! ## Limits
//!
//! - A failing current-directory read is reported as `current directory:
//!   <cause>`.

/// The tree directory: `--Tree`, `LandTree`, or the current directory when it
/// holds `serve.js`.
pub(in super::super::super) fn Fn(
	Explicit: Option<PathBuf>,
) -> Result<PathBuf, String> {
	let Current = Hosted::Environment::Current_Directory::Fn()
		.map_err(|Cause| format!("current directory: {Cause}"))?;

	ResolveTree::Fn(
		Explicit,
		Hosted::Environment::Typed::ReadLandTree(),
		Current,
	)
}

use std::path::PathBuf;

use super::ResolveTree;
