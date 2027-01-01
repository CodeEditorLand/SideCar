//! # Download::Support::Layout::GetPlatformMatrix: the five vendored platform rows
//!
//! ## Contract
//!
//! - `Fn() -> Vec<PlatformTarget::LayoutPlatformTarget>`: the five target
//!   triples SideCar vendors Node for (win-x64, linux-x64, linux-arm64,
//!   darwin-x64, darwin-arm64).
//!
//! ## Limits
//!
//! - Fixed matrix; adding a platform is a code edit here.

/// Defines the matrix of platforms to target. Each entry specifies how to
/// download and identify binaries for a specific architecture.
pub(in super::super::super) fn Fn() -> Vec<PlatformTarget::LayoutPlatformTarget>
{
	vec![
		PlatformTarget::LayoutPlatformTarget {
			DownloadIdentifier: "win-x64".to_string(),

			ArchiveExtension: "zip".to_string(),

			TauriTargetTriple: "x86_64-pc-windows-msvc".to_string(),
		},
		PlatformTarget::LayoutPlatformTarget {
			DownloadIdentifier: "linux-x64".to_string(),

			ArchiveExtension: "tar.gz".to_string(),

			TauriTargetTriple: "x86_64-unknown-linux-gnu".to_string(),
		},
		PlatformTarget::LayoutPlatformTarget {
			DownloadIdentifier: "linux-arm64".to_string(),

			ArchiveExtension: "tar.gz".to_string(),

			TauriTargetTriple: "aarch64-unknown-linux-gnu".to_string(),
		},
		PlatformTarget::LayoutPlatformTarget {
			DownloadIdentifier: "darwin-x64".to_string(),

			ArchiveExtension: "tar.gz".to_string(),

			TauriTargetTriple: "x86_64-apple-darwin".to_string(),
		},
		PlatformTarget::LayoutPlatformTarget {
			DownloadIdentifier: "darwin-arm64".to_string(),

			ArchiveExtension: "tar.gz".to_string(),

			TauriTargetTriple: "aarch64-apple-darwin".to_string(),
		},
	]
}

use super::PlatformTarget;
