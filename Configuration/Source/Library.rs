//! # SideCar::Library: SideCar Element crate root
//!
//! ## What this is
//!
//! Cocoon needs Node.js to run extensions; SideCar manages the embedded Node.js
//! binary — `Download` fetches the platform-specific build (no checksum
//! verification today, download cache `Cache.json`, `.gitattributes` LFS
//! tracking) and `Assembly` wires it so Mountain can spawn it as a sidecar; no
//! system Node.js installation is required.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; checksum verification of
//!   downloads is not performed today.
//! Schema index: this file declares its children and holds no definition of its
//! own.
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

pub mod Assembly;

/// Platform-aware binary download module (checksum verification is not
/// performed today).
///
/// Downloads Node.js binaries for the current OS/arch, manages a download
/// cache (`Cache.json`), and maintains `.gitattributes` for Git LFS tracking.
pub mod Download;
