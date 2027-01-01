//! # Download::Support::Layout::PlatformTarget: one target architecture
//!
//! ## Contract
//!
//! - `LayoutPlatformTarget`: the download identifier, archive extension and
//!   Tauri target triple for one platform row.
//!
//! ## Limits
//!
//! - Declaration only; `GetPlatformMatrix::Fn` owns the five rows.

/// Platform identifiers for a single target architecture.
///
/// Holds all identifiers needed to construct download URLs and target paths
/// for a given platform.
#[derive(Clone, Debug)]
pub(in super::super::super) struct LayoutPlatformTarget {
	/// The identifier used in the download URL (e.g., "win-x64",
	/// "linux-arm64").
	pub(in super::super::super) DownloadIdentifier: String,

	/// The file extension of the archive (e.g., "zip", "tar.gz").
	pub(in super::super::super) ArchiveExtension: String,

	/// The official Tauri target triple for this platform (e.g.,
	/// "x86_64-pc-windows-msvc").
	pub(in super::super::super) TauriTargetTriple: String,
}
