//! # Run::Support::Binary::Triple: the target triple directory SideCar vendors Node under
//!
//! ## Contract
//!
//! - `Fn() -> String`: `{ARCH}-{OS}` with macOS mapped to `apple-darwin`, Linux
//!   to `unknown-linux-gnu` and Windows to `pc-windows-msvc`.
//!
//! ## Limits
//!
//! - Unknown architectures and OSes pass through unchanged.

/// The target triple directory SideCar vendors Node under.
pub(in super::super::super) fn Fn() -> String {

	let Arch = match Hosted::Platform::Arch::Const {
		"aarch64" => "aarch64",

		"x86_64" => "x86_64",

		Other => Other,
	};

	let OS = match Hosted::Platform::OS::Const {
		"macos" => "apple-darwin",

		"linux" => "unknown-linux-gnu",

		"windows" => "pc-windows-msvc",

		Other => Other,
	};

	format!("{Arch}-{OS}")
}
