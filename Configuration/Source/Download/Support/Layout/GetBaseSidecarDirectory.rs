//! # Download::Support::Layout::GetBaseSidecarDirectory: resolve the crate root from the executable
//!
//! ## Contract
//!
//! - `Fn() -> Result<PathBuf>`: resolves the base directory from the current
//!   executable's parent through `FindBaseSidecarDirectory::Fn`.
//!
//! ## Limits
//!
//! - Refuses a missing executable directory or a missing crate marker.

/// Returns the root directory where all sidecars will be stored.
/// This is determined dynamically by walking up from the executable's
/// location until it finds a directory holding
/// `Configuration/Source/Library.rs`, a `Cargo.toml` whose `package.name` is
/// `SideCar` beside `Configuration/Source`, or `Element/SideCar/Cargo.toml`
/// with the same name and layout; it returns that directory or the
/// `Element/SideCar` subdirectory.
pub(in super::super::super) fn Fn() -> Result<PathBuf> {
	let CurrentExePath = env::current_exe()
		.context("Failed to get the path of the current executable.")?;

	FindBaseSidecarDirectory::Fn(
		CurrentExePath
			.parent()
			.context("Executable must be in a directory (not the root).")?,
	)
	.ok_or_else(|| {
		anyhow!(
			"Could not determine the SideCar base directory. The executable \
			 should be built from within the SideCar crate or from the workspace \
			 containing Element/SideCar. Searched up from: {}",
			CurrentExePath.display()
		)
	})
}

use std::env;
use std::path::PathBuf;

use anyhow::{Context, Result, anyhow};

use super::FindBaseSidecarDirectory;
