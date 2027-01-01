//! # CLI::Serve::Root: the parser that owns the Serve verb
//!
//! ## Contract
//!
//! - `ServeRootRow`: the clap root parser named `SideCarServe` with one
//!   optional `CLI::Serve::Verb::ServeVerbEnum` subcommand.
//! - `MUST` an absent verb yield `None`; `CLI::Serve::Run::Fn` dispatches the
//!   declared default `Serve` verb for it (mechanism: `Option` field).
//! - Refuses a global flag table: the parser has no flag fields; flags belong
//!   to the verb that reads them (mechanism: struct shape).
//!
//! ## Limits
//!
//! - Does not validate or dispatch the verb; `CLI::Serve::Run::Fn` owns
//!   dispatch.
//! - Nothing at this level: declaration file.
//!
//! Because: the `SideCarServe` binary is its own program name, so it carries
//! its own root parser beside the `SideCar` one.

/// The root parser: the program name and its one optional verb.
#[derive(Parser, Debug, Clone)]
#[command(
	name = "SideCarServe",
	version = crate::CLI::Version::Identity,
	about = "SideCarServe: launch the node server for a derived tree"
)]
pub struct ServeRootRow {
	/// The verb to run, or none when the binary was started bare.
	#[command(subcommand)]
	pub Verb: Option<crate::CLI::Serve::Verb::ServeVerbEnum>,
}

use clap::Parser;
