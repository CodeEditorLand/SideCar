//! # CLI::Download::Root: the parser that owns the Download verb
//!
//! ## Contract
//!
//! - `DownloadRootRow`: the clap root parser named `Download` with one optional
//!   `CLI::Download::Verb::DownloadVerbEnum` subcommand.
//! - `MUST` an absent verb yield `None`; `CLI::Download::Run::Fn` dispatches
//!   the declared default `Vendor` verb for it (mechanism: `Option` field).
//! - Refuses a global flag table: the parser has no flag fields; flags belong
//!   to the verb that reads them (mechanism: struct shape).
//!
//! ## Limits
//!
//! - Does not validate or dispatch the verb; `CLI::Download::Run::Fn` owns
//!   dispatch.
//! - Nothing at this level: declaration file.
//!
//! Because: the `Download` binary is its own program name, so it carries its
//! own root parser beside the `SideCar` one.

/// The root parser: the program name and its one optional verb.
#[derive(Parser, Debug, Clone)]
#[command(
	name = "Download",
	version = crate::CLI::Version::Identity,
	about = "Download: vendor every missing or outdated sidecar binary"
)]
pub struct DownloadRootRow {
	/// The verb to run, or none when the binary was started bare.
	#[command(subcommand)]
	pub Verb: Option<crate::CLI::Download::Verb::DownloadVerbEnum>,
}

use clap::Parser;
