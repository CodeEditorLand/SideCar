//! # Run::Support::Directory::ResolveTree: choose the tree directory by precedence
//!
//! ## Contract
//!
//! - `Fn(<Explicit>, <EnvTree>, <Current>) -> Result<PathBuf, String>`:
//!   explicit path, then `LandTree`, then `Current` when it holds `serve.js`.
//!
//! ## Limits
//!
//! - The explicit path is not checked for `serve.js` here; `Fn` checks it.

/// Resolves the tree directory from the explicit path, the `LandTree`
/// environment value, then `Current` when it holds `serve.js`.
pub(in super::super::super) fn Fn(
	Explicit: Option<PathBuf>,

	EnvTree: Option<String>,

	Current: PathBuf,
) -> Result<PathBuf, String> {
	if let Some(Each) = Explicit {
		return Ok(Each);
	}

	if let Some(Each) = EnvTree {
		return Ok(PathBuf::from(Each));
	}

	if Current.join("serve.js").is_file() {
		return Ok(Current);
	}

	Err("no tree: pass --Tree <dir>, set LandTree, or run from the directory \
	     that holds serve.js"
		.to_string())
}

use std::path::PathBuf;
