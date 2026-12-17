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
	clippy::single_match
)]

//! # SideCar: Pre-Built Node.js Binary Manager
//!
//! Cocoon needs Node.js to run VS Code extensions. SideCar manages the
//! embedded Node.js binary: downloading platform-specific builds and spawning
//! Node.js as a Tauri sidecar process. Checksum verification of downloads is
//! not performed today.
//!
//! No system Node.js installation required - Land ships its own.
//!
//! ## Overview
//!
//! 1. **Downloads** the correct Node.js binary for the current OS and arch
//! 2. **Extracts** the download; no checksum verification is performed today
//! 3. **Spawns** Node.js as a managed sidecar that Mountain can monitor
//!
//! ## Modules
//!
//! - [`Download`]: Platform-aware binary fetching (no checksum verification is
//!   performed today)
//!
//! ## Binary targets
//!
//! - `SideCar` (`Source/main.rs`): Application entry point that initialises
//!   telemetry, then runs the vendoring pipeline from [`Download::Fn`].
//! - `Download` (`Source/Download.rs`): Standalone vendoring binary that
//!   downloads sidecar runtimes into the repository.

pub mod Assembly;

/// Platform-aware binary download module (checksum verification is not
/// performed today).
///
/// Downloads Node.js binaries for the current OS/arch, manages a download
/// cache (`Cache.json`), and maintains `.gitattributes` for Git LFS tracking.
pub mod Download;
