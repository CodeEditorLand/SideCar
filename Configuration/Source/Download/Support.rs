//! # Download::Support: private helper category router
//!
//! ## Contract
//!
//! - Declares the private helper categories `Layout`, `Network` and `Tasks`
//!   used by `Download::Fn`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its helpers.

pub(super) mod Layout;

pub(super) mod Network;

pub(super) mod Tasks;
