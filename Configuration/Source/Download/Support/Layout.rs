//! # Download::Support::Layout: layout and configuration helpers
//!
//! ## Contract
//!
//! - Declares `FindBaseSidecarDirectory`, `GetBaseSidecarDirectory`,
//!   `GetPlatformMatrix`, `GetSidecarsToFetch`, `PlatformTarget` and
//!   `UpdateGitattributes`; each child owns one layout concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod FindBaseSidecarDirectory;

pub(in super::super) mod GetBaseSidecarDirectory;

pub(in super::super) mod GetPlatformMatrix;

pub(in super::super) mod GetSidecarsToFetch;

pub(in super::super) mod PlatformTarget;

pub(in super::super) mod UpdateGitattributes;
