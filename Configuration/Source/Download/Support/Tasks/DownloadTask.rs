//! # Download::Support::Tasks::DownloadTask: one download-and-install operation
//!
//! ## Contract
//!
//! - `TasksDownloadTask`: all paths, identifiers and archive metadata needed by
//!   `ProcessDownloadTask::Fn`.
//!
//! ## Limits
//!
//! - Declaration only; `Fn` builds one task per missing or outdated binary.

/// Parameters for a single download-and-install operation.
///
/// Created for each binary that needs downloading. Provides all paths,
/// identifiers, and archive metadata needed by [`ProcessDownloadTask::Fn`](super::ProcessDownloadTask::Fn).
#[derive(Clone, Debug)]
pub(in super::super::super) struct TasksDownloadTask {
	/// The name of the sidecar (e.g., "NODE").
	pub(in super::super::super) SidecarName: String,

	/// The major version string requested (e.g., "24").
	pub(in super::super::super) MajorVersion: String,

	/// The full, resolved version string (e.g., "v24.0.0").
	pub(in super::super::super) FullVersion: String,

	/// The complete URL to download the archive from.
	pub(in super::super::super) DownloadURL: String,

	/// The directory where temporary folders for this task will be created.
	pub(in super::super::super) TempParentDirectory: PathBuf,

	/// The final destination directory for the extracted binaries.
	pub(in super::super::super) DestinationDirectory: PathBuf,

	/// The type of archive to be downloaded.
	pub(in super::super::super) ArchiveType: ArchiveType::TasksArchiveType,

	/// The name of the root folder inside the archive once extracted.
	pub(in super::super::super) ExtractedFolderName: String,

	/// The Tauri target triple for this download task.
	pub(in super::super::super) TauriTargetTriple: String,
}

use std::path::PathBuf;

use super::ArchiveType;
