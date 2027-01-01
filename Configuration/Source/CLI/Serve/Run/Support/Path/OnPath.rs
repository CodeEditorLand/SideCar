//! # Run::Support::Path::OnPath: find an executable on `PATH`
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> Option<PathBuf>`: probes `Name` and `Name` plus each
//!   `Suffixes::Fn` entry in each `PATH` directory; returns the first regular
//!   file.
//!
//! ## Limits
//!
//! - Returns `None` when `PATH` is unset or no candidate exists.

/// Finds an executable named `Name` on `PATH`.
///
/// Probes `Name` and `Name` plus each suffix from `Suffixes::Fn` in each
/// `PATH` directory; returns the first regular file found.
pub(in super::super::super) fn Fn(Name: &str) -> Option<PathBuf> {
	let Paths = Hosted::Environment::Read::OS("PATH")?;

	let Directories: Vec<PathBuf> = std::env::split_paths(&Paths).collect();

	Probe::Fn(&Directories, &Candidates::Fn(Name, &Suffixes::Fn()))
}

use std::path::PathBuf;

use super::{Candidates, Probe, Suffixes};
