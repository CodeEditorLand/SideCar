//! # Download::Support::Layout::GetPlatformMatrix: the five vendored platform rows
//!
//! ## Contract
//!
//! - `Fn() -> Vec<PlatformTarget::LayoutPlatformTarget>`: the five rows SideCar
//!   vendors Node for (win-x64, linux-x64, linux-arm64, darwin-x64,
//!   darwin-arm64) in fixed order. `TauriTargetTriple` is mapped from the one
//!   `Hosted::Platform::Target::Triple` owner by the row's compile-time OS and
//!   architecture (`windows`/`x86_64`, `linux`/`x86_64`, `linux`/`aarch64`,
//!   `macos`/`x86_64`, `macos`/`aarch64`); `DownloadIdentifier` and
//!   `ArchiveExtension` are SideCar product facts stated once here.
//!
//! ## Limits
//!
//! - Fixed matrix; adding a platform is a code edit here (triples stay owned by
//!   `Hosted::Platform::Target`).

/// Defines the matrix of platforms to target. Each entry specifies how to
/// download and identify binaries for a specific architecture.
pub(in super::super::super) fn Fn() -> Vec<PlatformTarget::LayoutPlatformTarget>
{
	vec![
		PlatformTarget::LayoutPlatformTarget {
			DownloadIdentifier: "win-x64".to_string(),

			ArchiveExtension: "zip".to_string(),

			TauriTargetTriple: Hosted::Platform::Target::Triple(
				"windows", "x86_64",
			),
		},
		PlatformTarget::LayoutPlatformTarget {
			DownloadIdentifier: "linux-x64".to_string(),

			ArchiveExtension: "tar.gz".to_string(),

			TauriTargetTriple: Hosted::Platform::Target::Triple(
				"linux", "x86_64",
			),
		},
		PlatformTarget::LayoutPlatformTarget {
			DownloadIdentifier: "linux-arm64".to_string(),

			ArchiveExtension: "tar.gz".to_string(),

			TauriTargetTriple: Hosted::Platform::Target::Triple(
				"linux", "aarch64",
			),
		},
		PlatformTarget::LayoutPlatformTarget {
			DownloadIdentifier: "darwin-x64".to_string(),

			ArchiveExtension: "tar.gz".to_string(),

			TauriTargetTriple: Hosted::Platform::Target::Triple(
				"macos", "x86_64",
			),
		},
		PlatformTarget::LayoutPlatformTarget {
			DownloadIdentifier: "darwin-arm64".to_string(),

			ArchiveExtension: "tar.gz".to_string(),

			TauriTargetTriple: Hosted::Platform::Target::Triple(
				"macos", "aarch64",
			),
		},
	]
}

use super::PlatformTarget;
