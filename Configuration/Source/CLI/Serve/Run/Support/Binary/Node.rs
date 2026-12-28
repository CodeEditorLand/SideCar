//! # Run::Support::Binary::Node: resolve the Node binary
//!
//! ## Contract
//!
//! - `Fn(<Explicit>) -> Result<PathBuf, String>`: explicit path, `Node` env
//!   var, vendored, or `node` on `PATH` through `ResolveNode::Fn`.
//!
//! ## Limits
//!
//! - Refuses when none of the four sources resolves to a file.

/// The Node binary to run: explicit path, `Node` env var, vendored, or `node`
/// on `PATH`.
pub(in super::super::super) fn Fn(
	Explicit:Option<PathBuf>,
) -> Result<PathBuf, String> {

	ResolveNode::Fn(
		Explicit,

		Hosted::Environment::Typed::ReadNode(),

		Vendored::Fn(),

		OnPath::Fn("node"),
	)
}

use std::path::PathBuf;

use super::{super::Path::OnPath, ResolveNode, Vendored};
