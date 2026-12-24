//! # Download::Support::Network: fetch, stream and checksum helpers
//!
//! ## Contract
//!
//! - Declares `DownloadFile`, `FetchNodeVersions`, `NodeVersionInfo`,
//!   `ParseChecksum`, `ResolveLatestPatchVersion`, `Sha256File` and
//!   `VerifyChecksum`; each child owns one network concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod DownloadFile;

pub(in super::super) mod FetchNodeVersions;

pub(in super::super) mod NodeVersionInfo;

pub(in super::super) mod ParseChecksum;

pub(in super::super) mod ResolveLatestPatchVersion;

pub(in super::super) mod Sha256File;

pub(in super::super) mod VerifyChecksum;
