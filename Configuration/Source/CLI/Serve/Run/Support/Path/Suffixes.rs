//! # Run::Support::Path::Suffixes: executable name suffixes to probe
//!
//! ## Contract
//!
//! - `Fn() -> Vec<String>`: on Windows every `PATHEXT` entry in order (falling
//!   back to `.COM;.EXE;.BAT;.CMD`); elsewhere the platform executable suffix.
//!
//! ## Limits
//!
//! - Reads the process environment on each call.

/// Executable name suffixes probed for a bare command name.
///
/// On Windows every `PATHEXT` entry is honoured, in the order the variable
/// lists them, falling back to `.COM;.EXE;.BAT;.CMD` when `PATHEXT` is unset
/// or empty. Elsewhere the platform executable suffix is the only one.
pub(in super::super::super) fn Fn() -> Vec<String> {

	#[cfg(windows)]
	{
		return ParsePathExt::Fn(
			&Hosted::Environment::Typed::ReadPathExt().unwrap_or_default(),
		);
	}

	#[cfg(not(windows))]
	{
		vec![String::from(std::env::consts::EXE_SUFFIX)]
	}
}

use super::ParsePathExt;
