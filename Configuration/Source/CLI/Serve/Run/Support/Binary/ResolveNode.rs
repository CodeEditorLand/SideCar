//! # Run::Support::Binary::ResolveNode: choose the Node binary by precedence
//!
//! ## Contract
//!
//! - `Fn(<Explicit>, <EnvNode>, <VendoredPath>, <PathNode>) -> Result<PathBuf,
//!   String>`: explicit path, then `Node` env value, then vendored, then
//!   `PATH`; refuses an explicit non-file and a missing candidate.
//!
//! ## Limits
//!
//! - A non-file `Node` env value falls through to the vendored build.

/// Resolves the Node binary from the explicit path, the `Node` environment
/// value, the vendored path, then `node` on `PATH`.
pub(in super::super::super) fn Fn(
	Explicit: Option<PathBuf>,

	EnvNode: Option<String>,

	VendoredPath: Option<PathBuf>,

	PathNode: Option<PathBuf>,
) -> Result<PathBuf, String> {
	if let Some(Each) = Explicit {
		if Each.is_file() {
			return Ok(Each);
		}

		return Err(format!("--Node {} is not a file", Each.display()));
	}

	if let Some(Each) = EnvNode {
		let Path = PathBuf::from(&Each);

		if Path.is_file() {
			return Ok(Path);
		}
	}

	if let Some(Each) = VendoredPath {
		return Ok(Each);
	}

	if let Some(Each) = PathNode {
		return Ok(Each);
	}

	Err("no node: pass --Node <file>, set Node, vendor a Node build, or \
	     install node on PATH"
		.to_string())
}

use std::path::PathBuf;
