//! # CLI::Serve::Verb: every verb the SideCarServe binary understands
//!
//! ## Contract
//!
//! - `ServeVerbEnum`: the closed set of SideCarServe verbs, one variant per
//!   command spelling (`Serve`).
//! - `MUST` write out every command spelling with `#[command(name = "...")]`
//!   and every long flag with `#[arg(long = "...")]` (mechanism: explicit
//!   attributes; no `rename_all`).
//! - `MUST` match this enum exhaustively in `CLI::Serve::Run::Fn` (mechanism:
//!   `match` without a wildcard).
//! - Refuses a lowercase or derived command spelling when clap parses the
//!   command line (mechanism: explicit `#[command(name = "...")]`).
//!
//! ## Limits
//!
//! - Does not dispatch or implement a verb; `CLI::Serve::Run::Fn` matches this
//!   enum and the `Serve` helper owns the work.
//!
//! Because: one enum means a verb cannot be added to the parser and
//! forgotten by the dispatcher.

/// The SideCarServe verbs, one command seam at a time.
#[derive(Subcommand, Debug, Clone)]
pub enum ServeVerbEnum {
	/// Launch the node server for a derived tree
	#[command(name = "Serve")]
	Serve {
		/// The derived tree holding `serve.js`
		#[arg(long = "Tree", alias = "tree")]
		Tree: Option<PathBuf>,

		/// The Node binary to run
		#[arg(long = "Node", alias = "node")]
		Node: Option<PathBuf>,

		/// The port the server listens on
		#[arg(long = "Port", alias = "port")]
		Port: Option<String>,
	},
}

use std::path::PathBuf;

use clap::Subcommand;
