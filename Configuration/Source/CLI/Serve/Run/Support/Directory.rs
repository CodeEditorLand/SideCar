//! # Run::Support::Directory: served tree resolution helpers
//!
//! ## Contract
//!
//! - Declares `ResolveTree` and `Tree`; each child owns one tree concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod ResolveTree;

pub(in super::super) mod Tree;
