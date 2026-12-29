//! # Download::Tests: the vendoring pipeline unit tests
//!
//! ## Contract
//!
//! - `Catalog`: `ThePlatformMatrixNamesEveryTarget`,
//!   `TheSidecarListNamesNodeMajors` and
//!   `ResolveLatestPatchVersionPicksTheMajor`.
//! - `Cache`: `CacheRoundTripsSortedAndRecoversFromMalformedFiles` and
//!   `CacheRejectsForeignSchemaAndInvalidEntries`.
//! - `Integrity`: `ParseChecksumSelectsTheNamedFileCaseInsensitively` and
//!   `SHA256FileHashesKnownBytes`.
//! - `Layout`: `FindBaseSidecarDirectoryRecognizesCrateAndWorkspaceLayouts`.
//! - `Gitattributes`: `UpdateGitattributesCreatesAndIsIdempotent` and
//!   `UpdateGitattributesAppendsOnlyTheMissingRules`.
//!
//! ## Limits
//!
//! - No network request is made; each test uses a temporary directory or pure
//!   input.

/// Platform matrix, sidecar list and version resolution tests.
mod Catalog;

/// Cache round-trip and recovery tests.
mod Cache;

/// Checksum parsing and file hashing tests.
mod Integrity;

/// Base sidecar directory layout tests.
mod Layout;

/// `.gitattributes` update tests.
mod Gitattributes;
