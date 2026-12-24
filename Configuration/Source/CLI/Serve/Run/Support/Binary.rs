//! # Run::Support::Binary: Node binary resolution helpers
//!
//! ## Contract
//!
//! - Declares `Node`, `ResolveNode`, `SelectVendored`, `Triple`, `Vendored`
//!   and `VersionKey`; each child owns one binary concern.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod Node;

pub(in super::super) mod ResolveNode;

pub(in super::super) mod SelectVendored;

pub(in super::super) mod Triple;

pub(in super::super) mod Vendored;

pub(in super::super) mod VersionKey;
