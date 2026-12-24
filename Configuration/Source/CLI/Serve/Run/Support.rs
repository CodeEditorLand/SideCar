//! # Run::Support: private helper category router
//!
//! ## Contract
//!
//! - Declares the private helper categories `Binary`, `Directory` and `Path`
//!   used by `Run::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its helpers.

pub(super) mod Binary;

pub(super) mod Directory;

pub(super) mod Path;
