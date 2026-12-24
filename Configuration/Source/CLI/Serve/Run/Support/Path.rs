//! # Run::Support::Path: executable lookup and `PATH` helpers
//!
//! ## Contract
//!
//! - Declares `Candidates`, `OnPath`, `ParsePathExt`, `Probe` and `Suffixes`;
//!   each child owns one lookup concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod Candidates;

pub(in super::super) mod OnPath;

pub(in super::super) mod ParsePathExt;

pub(in super::super) mod Probe;

pub(in super::super) mod Suffixes;
