//! # Download::Support::Tasks::ArchiveType: the archive kinds the vendoring pipeline handles
//!
//! ## Contract
//!
//! - `Enum::Zip`: a ZIP archive (Windows distributions).
//! - `Enum::TarGz`: a gzip-compressed tar archive (Linux and macOS
//!   distributions).
//!
//! ## Limits
//!
//! - Declaration only; `ExtractArchive::Fn` owns the extraction logic.

/// Defines the type of archive being handled, which determines the extraction
/// logic.
#[derive(Clone, Debug, PartialEq)]
pub(in super::super::super) enum TasksArchiveType {

	/// A ZIP archive (Windows distributions).
	Zip,

	/// A gzip-compressed tar archive (Linux and macOS distributions).
	TarGz,
}
