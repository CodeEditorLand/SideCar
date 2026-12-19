//! # SideCar::Main: SideCar binary entry point
//!
//! ## Contract
//!
//! - `main()`: calls `SideCar::Download::Fn()` and reports a fatal pipeline
//!   error by logging it and exiting with status 1 (mechanism: `match` on
//!   `Result`).
//! - `MUST NOT` initialise telemetry here; `SideCar::Download::Fn` is the
//!   single init point for both binaries (mechanism: no telemetry call in
//!   `main`; `Common::Telemetry::Initialize` is not idempotent).
//!
//! ## Limits
//!
//! - Checksum verification of downloads is not performed today.
//! - The library target intentionally holds no `main`; the vendoring pipeline
//!   and its per-file degradation live in `SideCar::Download`.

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
