//! # SideCar::Main: SideCar binary entry point
//!
//! ## What this is
//!
//! Application entry point running the sidecar vendoring pipeline
//! (`SideCar::Download::Fn`: platform resolution, download, cache and
//! `.gitattributes` bookkeeping); telemetry is initialised exactly once inside
//! `SideCar::Download::Fn`, the shared pipeline entry point for both binaries;
//! the library target intentionally holds no `main`.
//!
//! ## What it refuses
//!
//! - A fatal pipeline error: logged with its cause and reported through exit
//!   status 1; checksum verification is not performed today; this entry never
//!   initialises telemetry a second time.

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

use log::error;

fn main() {
	// [Boot] [Telemetry] Telemetry is deliberately NOT initialised here.
	// `SideCar::Download::Fn` (called below) is the single canonical init point
	// for both binaries. Initialising here as well would call Common's
	// non-idempotent initializer twice and emit a duplicate session event.

	// The vendoring pipeline is the binary's responsibility. A fatal error is
	// logged with its cause and reported through the process exit status - the
	// pipeline itself degrades per-file, so this path is reached only when the
	// run cannot produce a usable sidecar at all.
	match SideCar::Download::Fn() {
		Ok(()) => {},

		Err(Error) => {
			error!("The application encountered a fatal error: {}", Error);

			std::process::exit(1);
		},
	}
}
