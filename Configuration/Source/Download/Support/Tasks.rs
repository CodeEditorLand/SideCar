//! # Download::Support::Tasks: download task and cache helpers
//!
//! ## Contract
//!
//! - Declares `ArchiveType`, `DownloadCache`, `DownloadTask`,
//!   `ExtractArchive` and `ProcessDownloadTask`; each child owns one task
//!   concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod ArchiveType;

pub(in super::super) mod DownloadCache;

pub(in super::super) mod DownloadTask;

pub(in super::super) mod ExtractArchive;

pub(in super::super) mod ProcessDownloadTask;
