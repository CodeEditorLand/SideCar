//! # LibrarySideCar::Library: SideCar Element crate root
//!
//! ## Contract
//!
//! - `MUST` declare the `Assembly` and `Download` child modules; holds no
//!   definition of its own.
//! - `Download` fetches the platform-specific Node.js build (download cache
//!   `Cache.json`, `.gitattributes` LFS tracking) and `Assembly` wires it so
//!   Mountain can spawn it as a sidecar.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Download` owns the fetch and
//!   `Assembly` owns the graph declaration.
//! - Downloads are verified against the sibling `SHASUMS256.txt` when the host
//!   publishes one.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

/// SideCar Element composite assembly declaration.
pub mod Assembly;

/// The product-plane boundary gate.
pub mod Boundary;

/// The parser trees and their dispatch.
pub mod CLI;

/// Node.js vendoring module (downloads verified against `SHASUMS256.txt`).
///
/// Downloads Node.js binaries for every platform in the vendoring matrix and
/// supported major version, manages a download cache (`Cache.json`), and
/// maintains `.gitattributes` for Git LFS tracking.
pub mod Download;
