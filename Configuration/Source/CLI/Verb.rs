//! # CLI::Verb: every verb the binary understands
//!
//! ## Contract
//!
//! - `CLIVerbEnum`: the closed set of SideCar verbs, one variant per command spelling
//!   (`Vendor`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   (mechanism: explicit attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Run::Fn` (mechanism: `match`
//!   without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Run::Fn` matches this enum
//!   and the `Download` module owns the work.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The SideCar verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum CLIVerbEnum {

	/// Vendor every missing or outdated sidecar binary
	#[command(name = "Vendor")]
	Vendor,
}

use clap::Subcommand;
