//! # CLI::Download::Run: the Download dispatcher
//!
//! ## Contract
//!
//! - `Fn(Verb: Option<Enum>) -> anyhow::Result<()>`: dispatch each parsed verb
//!   to the module that owns it; `None` dispatches the declared default
//!   `Vendor` verb.
//! - `MUST` cover every `CLI::Download::Verb::DownloadVerbEnum` variant with a named arm
//!   (mechanism: exhaustive `match`).
//! - Refuses a vendoring failure (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - Does not own verb behaviour; `Download::Fn` does.
//!
//! Because: an exhaustive `match` over `CLI::Download::Verb::DownloadVerbEnum` means a new
//! verb cannot be parsed and then silently ignored.

/// Dispatch one parsed verb to the module that owns it.
///
/// # Errors
///
/// Returns the vendoring error from `Download::Fn`.
pub fn Fn(Verb:Option<DownloadVerbEnum>) -> anyhow::Result<()> {

	match Verb {
		None | Some(DownloadVerbEnum::Vendor) => crate::Download::Fn(),
	}
}

use crate::CLI::Download::Verb::DownloadVerbEnum;
