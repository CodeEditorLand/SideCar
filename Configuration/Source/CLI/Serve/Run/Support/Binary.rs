//! # Run::Support::Binary: Node binary resolution helpers
//!
//! ## Contract
//!
//! - Declares `Node`, `ResolveNode` and `Vendored`; each child owns one binary
//!   concern. The shared platform triple table and SideCar-vendored Node
//!   selector/version ordering live in `Hosted::Platform::{Target, Node}`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file.

pub(in super::super) mod Node;

pub(in super::super) mod ResolveNode;

pub(in super::super) mod Vendored;
